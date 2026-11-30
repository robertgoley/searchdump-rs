//! Running child processes: logs, ids (L4-002), stop/cancel and runs file.

use crate::child::ChildStats;
use crate::child::child_stats;
use crate::signals::LiveGroups;
use crate::signals::kill_group;
use crate::storage::chrono_stamp;
use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;

/// 1.1-8: how long a child gets after SIGTERM (on SIGINT / SIGTERM / SIGHUP) before it is killed.
pub(crate) const CHILD_GRACE: Duration = Duration::from_secs(5);

/// N06: the wait before the first `--retryChildren` rerun; it doubles for each further one.
pub(crate) const CHILD_RETRY_DELAY: Duration = Duration::from_secs(5);
/// N06: the longest wait before a rerun.
pub(crate) const CHILD_RETRY_DELAY_MAX: Duration = Duration::from_secs(60);

/// N06: `searchdump`'s exit status for a transient failure a rerun is safe from
/// (`searchdump_rs::is_transient`).
pub(crate) const TRANSIENT_EXIT: i32 = 4;

/// N06: a child that ran and exited non-zero. The message is the one shown since 1.1; the exit
/// code stays readable through any context added on the way up ([`is_transient_child_failure`]).
#[derive(Debug)]
pub(crate) struct ChildFailed {
    pub(crate) code: Option<i32>,
    msg: String,
}

impl std::fmt::Display for ChildFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.msg)
    }
}

impl std::error::Error for ChildFailed {}

/// N06: the error is a child `searchdump` that exited 4 (transient, rerun-safe).
pub(crate) fn is_transient_child_failure(e: &anyhow::Error) -> bool {
    e.downcast_ref::<ChildFailed>()
        .is_some_and(|f| f.code == Some(TRANSIENT_EXIT))
}

/// N06: the wait before rerun `attempt` (1, 2, ...): `base`, doubled for each further rerun, at
/// most [`CHILD_RETRY_DELAY_MAX`].
pub(crate) fn retry_delay(base: Duration, attempt: u32) -> Duration {
    base.saturating_mul(1u32 << attempt.saturating_sub(1).min(16))
        .min(CHILD_RETRY_DELAY_MAX)
}

pub(crate) struct Runner {
    pub(crate) bin: PathBuf,
    /// L4-001: environment set for every child (the key passphrase; never on argv).
    pub(crate) child_env: Vec<(String, String)>,
    /// L4-001: variables removed from every child's environment (would override `child_env`).
    pub(crate) child_env_remove: Vec<String>,
    pub(crate) log_dir: PathBuf,
    pub(crate) common: Vec<String>,
    pub(crate) data_flags: Vec<String>,
    /// Set on Ctrl-C: no new step starts.
    pub(crate) cancelled: Arc<AtomicBool>,
    /// 1.1-8: cancelled on Ctrl-C together with `cancelled`; running children are stopped
    /// (SIGTERM, then SIGKILL after `grace`).
    pub(crate) cancel: CancellationToken,
    /// N01: the process groups of the running children, SIGKILLed on a force-quit.
    pub(crate) live: LiveGroups,
    pub(crate) grace: Duration,
    /// N06: `--retryChildren`: how often a child that exits 4 is run again (0: never).
    pub(crate) retry_children: u32,
    /// N06: the wait before the first rerun ([`retry_delay`]).
    pub(crate) retry_delay: Duration,
    /// 1.1-7: data runs get `--statsFile` (the binary is searchdump, see [`takes_stats_file`](crate::child::takes_stats_file)).
    pub(crate) stats: bool,
    /// 1.2: data runs get `--serverLimits=off` (the child is searchdump 1.2+; the parent sized
    /// them already).
    pub(crate) server_limits: bool,
    /// L4-002: every child run of this process, in start order (see [`ChildRun`]).
    pub(crate) runs: Mutex<Vec<ChildRun>>,
}

/// L4-002: one child run. The `id` (a v4 UUID) is in the parent's start/end lines, in the
/// child's environment (`$SEARCHDUMP_CHILD_ID`: searchdump puts it on every log line and in its
/// `--statsFile`), in the manifest entry of the index and in `LOGDIR/children.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub(crate) struct ChildRun {
    pub(crate) id: String,
    pub(crate) index: String,
    /// The step: the type (`settings`, `data`, ...) or the data part's label.
    pub(crate) step: String,
    pub(crate) log: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) pid: Option<u32>,
    /// Start time, seconds since the Unix epoch.
    pub(crate) started: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) seconds: Option<f64>,
    /// running, ok, failed or interrupted.
    pub(crate) status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) exit: Option<String>,
    /// N06: which `--retryChildren` rerun of the step this is (absent: the first run).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) retry: Option<u32>,
    /// The target index the child wrote and its uuid at the end (restores, from its stats).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) target_index: Option<serde_json::Value>,
}

pub(crate) use crate::formats::ChildRef;

/// L4-002: the `target_index` of a child's `--statsFile`, if any.
pub(crate) fn stats_target_index(stats_file: Option<&Path>) -> Option<serde_json::Value> {
    let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(stats_file?).ok()?).ok()?;
    v.get("target_index").filter(|t| !t.is_null()).cloned()
}

impl Runner {
    /// L4-002: the child runs of `index`, for its manifest entry.
    pub(crate) fn refs_for(&self, index: &str) -> Vec<ChildRef> {
        self.runs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .filter(|r| r.index == index)
            .map(|r| ChildRef {
                step: r.step.clone(),
                id: r.id.clone(),
                status: r.status.clone(),
            })
            .collect()
    }

    /// L4-002: write every child run to `LOGDIR/children.json` (the run's report).
    pub(crate) fn save_runs(&self) -> Result<PathBuf> {
        let path = self.log_dir.join("children.json");
        let runs = self.runs.lock().unwrap_or_else(|e| e.into_inner()).clone();
        fs::write(&path, serde_json::to_vec_pretty(&runs)?)
            .with_context(|| format!("write {}", path.display()))?;
        Ok(path)
    }

    fn update_run(&self, id: &str, f: impl FnOnce(&mut ChildRun)) {
        let mut runs = self.runs.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(r) = runs.iter_mut().find(|r| r.id == id) {
            f(r);
        }
    }

    /// Run searchdump once; output goes to LOGDIR/INDEX.KIND.log.
    pub(crate) async fn run(
        &self,
        index: &str,
        kind: &str,
        input: &str,
        output: &str,
        extra: &[String],
    ) -> Result<ChildStats> {
        self.run_as(index, kind, kind, input, output, extra).await
    }

    /// Like `run`, logging to LOGDIR/INDEX.LABEL.log (one log per data part).
    ///
    /// 1.1-8: the child is a `tokio::process` child, awaited without holding a runtime thread.
    /// On cancel it gets SIGTERM, then SIGKILL after `grace`; a child still running when its
    /// future is dropped is killed (`kill_on_drop`).
    ///
    /// 1.1-7: returns the counts the child reported ([`child_stats`]).
    ///
    /// N06: a child that exits 4 (transient, rerun-safe) runs again up to `retry_children` times,
    /// after [`retry_delay`]; each rerun logs to LOGDIR/INDEX.LABEL.retryN.log.
    pub(crate) async fn run_as(
        &self,
        index: &str,
        kind: &str,
        label: &str,
        input: &str,
        output: &str,
        extra: &[String],
    ) -> Result<ChildStats> {
        let mut attempt = 0;
        loop {
            let res = self
                .run_once(index, kind, label, input, output, extra, attempt)
                .await;
            let e = match res {
                Err(e) if attempt < self.retry_children && is_transient_child_failure(&e) => e,
                other => return other,
            };
            attempt += 1;
            let wait = retry_delay(self.retry_delay, attempt);
            eprintln!(
                "retry {attempt}/{}: {index} {label} exited {TRANSIENT_EXIT} (transient, safe to rerun); running it again in {}s",
                self.retry_children,
                wait.as_secs_f64()
            );
            tokio::select! {
                _ = tokio::time::sleep(wait) => {}
                _ = self.cancel.cancelled() => {
                    return Err(e.context(format!("interrupted before retry {attempt}")));
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn run_once(
        &self,
        index: &str,
        kind: &str,
        label: &str,
        input: &str,
        output: &str,
        extra: &[String],
        attempt: u32,
    ) -> Result<ChildStats> {
        if self.cancelled.load(Ordering::SeqCst) || self.cancel.is_cancelled() {
            bail!("interrupted");
        }
        let file_label = if attempt > 0 {
            format!("{label}.retry{attempt}")
        } else {
            label.to_string()
        };
        let log_path = self.log_dir.join(format!("{index}.{file_label}.log"));
        let log = fs::File::create(&log_path)
            .with_context(|| format!("create {}", log_path.display()))?;
        let stats_path = (self.stats && kind == "data").then(|| {
            self.log_dir
                .join(format!("{index}.{file_label}.stats.json"))
        });
        if let Some(p) = &stats_path {
            // never read the counts of an earlier run
            let _ = fs::remove_file(p);
        }
        // L4-002: this child's run id
        let id = uuid::Uuid::new_v4().to_string();
        let started_at = Instant::now();
        let mut child = {
            let mut cmd = tokio::process::Command::new(&self.bin);
            cmd.env(searchdump_rs::CHILD_ID_ENV, &id);
            cmd.arg(format!("--input={input}"))
                .arg(format!("--output={output}"))
                .arg(format!("--type={kind}"))
                .arg("--overwrite")
                .args(&self.common)
                .args(extra)
                .args(
                    stats_path
                        .iter()
                        .map(|p| format!("--statsFile={}", p.display())),
                )
                .envs(self.child_env.iter().map(|(k, v)| (k, v)))
                .stdin(Stdio::null())
                .stdout(log.try_clone()?)
                .stderr(log)
                .kill_on_drop(true);
            // 1.1-8: its own process group, so a terminal Ctrl-C reaches only this process.
            // The child then gets exactly one signal (our SIGTERM below); a SIGINT from the
            // terminal followed by our SIGTERM would be its second signal, a force-quit that
            // skips finishing in-flight requests and cleaning up staged output.
            for k in &self.child_env_remove {
                cmd.env_remove(k);
            }
            #[cfg(unix)]
            cmd.process_group(0);
            cmd.spawn()
                .with_context(|| format!("could not start {} (child {id})", self.bin.display()))?
        };
        let pid = child.id();
        // N01: known to a force-quit until this step returns
        let _live = pid.map(|p| LiveGroup::add(&self.live, p));
        eprintln!(
            "child {id} start: {index} {label} (pid {}, log {})",
            pid.map(|p| p.to_string()).unwrap_or_else(|| "?".into()),
            log_path.display()
        );
        self.runs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(ChildRun {
                id: id.clone(),
                index: index.to_string(),
                step: label.to_string(),
                log: log_path.display().to_string(),
                pid,
                started: chrono_stamp(),
                status: "running".into(),
                retry: (attempt > 0).then_some(attempt),
                ..Default::default()
            });
        let end = |status: &str, exit: String| {
            let secs = started_at.elapsed().as_secs_f64();
            eprintln!("child {id} end: {index} {label} {status} ({exit}) in {secs:.1}s");
            self.update_run(&id, |r| {
                r.status = status.to_string();
                r.exit = Some(exit.clone());
                r.seconds = Some((secs * 10.0).round() / 10.0);
                r.target_index = stats_target_index(stats_path.as_deref());
            });
        };
        let waited = tokio::select! {
            s = child.wait() => Some(s),
            _ = self.cancel.cancelled() => None,
        };
        let status = match waited {
            Some(s) => match s {
                Ok(s) => s,
                Err(e) => {
                    end("failed", format!("wait: {e}"));
                    return Err(anyhow!(e))
                        .with_context(|| format!("wait for {} (child {id})", self.bin.display()));
                }
            },
            None => {
                let how = stop_child(&mut child, self.grace).await;
                end("interrupted", how.clone());
                eprintln!(
                    "interrupted: stopped searchdump --type={kind} for {index} ({how}, child {id}); log: {}",
                    log_path.display()
                );
                bail!(
                    "interrupted: searchdump --type={kind} was stopped ({how}, child {id}); last lines of {}:\n{}",
                    log_path.display(),
                    tail(&log_path, 15)
                );
            }
        };
        if !status.success() {
            end("failed", status.to_string());
            return Err(ChildFailed {
                code: status.code(),
                msg: format!(
                    "searchdump --type={kind} failed ({status}, child {id}); last lines of {}:\n{}",
                    log_path.display(),
                    tail(&log_path, 15)
                ),
            }
            .into());
        }
        end("ok", status.to_string());
        Ok(child_stats(stats_path.as_deref(), &log_path))
    }
}

/// 1.1-8: stop a running child: SIGTERM (searchdump then finishes its in-flight requests and
/// exits), SIGKILL when it is still running after `grace`. Says what happened.
///
/// N01: on unix the child leads its own process group (`process_group(0)`), so a signal sent to
/// the parent's group never reaches it; both signals go to the child's whole group, so whatever
/// it started stops too.
pub(crate) async fn stop_child(child: &mut tokio::process::Child, grace: Duration) -> String {
    if let Ok(Some(status)) = child.try_wait() {
        return format!("it had already exited, {status}");
    }
    if let Some(pid) = child.id() {
        send_term(pid).await;
    }
    match tokio::time::timeout(grace, child.wait()).await {
        Ok(Ok(status)) => format!("SIGTERM, {status}"),
        Ok(Err(e)) => format!("SIGTERM, then waiting failed: {e}"),
        Err(_) => {
            if let Some(pid) = child.id() {
                kill_group("KILL", pid).await;
            }
            // the leader itself, also where there are no process groups
            let _ = child.start_kill();
            match child.wait().await {
                Ok(status) => format!("SIGKILL after {grace:?} without exiting, {status}"),
                Err(e) => format!("SIGKILL after {grace:?}, then waiting failed: {e}"),
            }
        }
    }
}

/// SIGTERM to the process group `pid` leads (N01), through `kill(1)`: this binary forbids unsafe
/// code, so no `libc::kill`. Elsewhere there is no SIGTERM; the child is killed once the grace
/// period ends.
pub(crate) async fn send_term(pid: u32) {
    kill_group("TERM", pid).await;
}

/// N01: a running child's process group in [`Runner::live`] until dropped.
struct LiveGroup {
    live: LiveGroups,
    pid: u32,
}

impl LiveGroup {
    fn add(live: &LiveGroups, pid: u32) -> Self {
        live.lock().unwrap_or_else(|e| e.into_inner()).insert(pid);
        LiveGroup {
            live: live.clone(),
            pid,
        }
    }
}

impl Drop for LiveGroup {
    fn drop(&mut self) {
        self.live
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.pid);
    }
}

pub(crate) fn tail(path: &Path, n: usize) -> String {
    let Ok(f) = fs::File::open(path) else {
        return String::new();
    };
    let lines: Vec<String> = BufReader::new(f).lines().map_while(Result::ok).collect();
    lines[lines.len().saturating_sub(n)..]
        .iter()
        .map(|l| format!("    {l}"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::child::CountSource;

    /// 1.1-8: a Runner whose "searchdump" is a shell script.
    #[cfg(unix)]
    fn script_runner(dir: &Path, body: &str, grace: Duration) -> Runner {
        use std::os::unix::fs::PermissionsExt;
        // a new file each time: never rewrite a script a child may still be executing
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        let bin = dir.join(format!("fake-searchdump-{n}.sh"));
        // Written by a short-lived sh, not by this process: a write fd held here would be inherited
        // by a child another test forks at the same moment, and exec'ing the script then fails with
        // ETXTBSY ("Text file busy", rust-lang/rust#114554) until that child has exec'd.
        let ok = std::process::Command::new("/bin/sh")
            .args(["-c", r#"printf '%s\n' "$1" > "$0" && chmod 755 "$0""#])
            .arg(&bin)
            .arg(format!("#!/bin/sh\n{body}"))
            .status()
            .unwrap()
            .success();
        assert!(ok, "could not write {}", bin.display());
        debug_assert!(fs::metadata(&bin).unwrap().permissions().mode() & 0o111 != 0);
        Runner {
            runs: Mutex::new(vec![]),
            child_env: vec![],
            child_env_remove: vec![],
            bin,
            log_dir: dir.to_path_buf(),
            common: vec![],
            data_flags: vec![],
            cancelled: Arc::new(AtomicBool::new(false)),
            cancel: CancellationToken::new(),
            live: Default::default(),
            grace,
            retry_children: 0,
            retry_delay: Duration::from_millis(50),
            stats: false,
            server_limits: false,
        }
    }

    /// N06: a script that exits 4 on its first `fails` runs, then 0 (counting in `dir/count`).
    #[cfg(unix)]
    fn flaky(dir: &Path, fails: u32) -> String {
        let c = dir.join("count");
        let _ = fs::remove_file(&c);
        format!(
            "n=$(cat {c} 2>/dev/null || echo 0)\necho $((n+1)) > {c}\n[ \"$n\" -ge {fails} ] || exit 4\nexit 0",
            c = c.display()
        )
    }

    /// N06: --retryChildren reruns a child that exits 4, and only that.
    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn retry_children_reruns_only_transient_exits() {
        let d = tempfile::tempdir().unwrap();
        let grace = Duration::from_secs(1);
        // two transient failures, then success: three runs, each with its own log
        let mut r = script_runner(d.path(), &flaky(d.path(), 2), grace);
        r.retry_children = 2;
        r.run("idx", "data", "in", "out", &[]).await.unwrap();
        let runs = r.runs.lock().unwrap().clone();
        assert_eq!(
            runs.iter()
                .map(|r| (r.retry, r.status.as_str()))
                .collect::<Vec<_>>(),
            [(None, "failed"), (Some(1), "failed"), (Some(2), "ok")]
        );
        for f in ["idx.data.log", "idx.data.retry1.log", "idx.data.retry2.log"] {
            assert!(d.path().join(f).exists(), "{f}");
        }
        // still exit 4 after the last rerun: a transient failure
        let mut r = script_runner(d.path(), &flaky(d.path(), 5), grace);
        r.retry_children = 1;
        let e = r.run("idx", "data", "in", "out", &[]).await.unwrap_err();
        assert!(is_transient_child_failure(&e), "{e:#}");
        assert!(format!("{e:#}").contains("exit status: 4"), "{e:#}");
        assert_eq!(r.runs.lock().unwrap().len(), 2);
        // default 0: no rerun, but the failure is still known to be transient
        let r = script_runner(d.path(), &flaky(d.path(), 5), grace);
        let e = r.run("idx", "data", "in", "out", &[]).await.unwrap_err();
        assert!(is_transient_child_failure(&e), "{e:#}");
        assert_eq!(r.runs.lock().unwrap().len(), 1);
        // any other exit status is never rerun
        let mut r = script_runner(d.path(), "exit 1", grace);
        r.retry_children = 3;
        let e = r.run("idx", "data", "in", "out", &[]).await.unwrap_err();
        assert!(!is_transient_child_failure(&e), "{e:#}");
        assert_eq!(r.runs.lock().unwrap().len(), 1);
    }

    /// N06: a signal during the wait before a rerun stops at once, starting nothing new.
    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn retry_wait_is_cancelled_by_a_signal() {
        let d = tempfile::tempdir().unwrap();
        let mut r = script_runner(d.path(), "exit 4", Duration::from_secs(1));
        r.retry_children = 3;
        r.retry_delay = Duration::from_secs(20);
        let r = Arc::new(r);
        let task = {
            let r = r.clone();
            tokio::spawn(async move { r.run("idx", "data", "in", "out", &[]).await })
        };
        tokio::time::sleep(Duration::from_millis(500)).await;
        r.cancel.cancel();
        let e = tokio::time::timeout(Duration::from_secs(3), task)
            .await
            .expect("not waiting out the retry delay")
            .unwrap()
            .unwrap_err();
        assert!(
            format!("{e:#}").contains("interrupted before retry 1"),
            "{e:#}"
        );
        assert_eq!(r.runs.lock().unwrap().len(), 1);
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig { cases: 2_000, ..Default::default() })]

        /// N09: the wait before a rerun never shrinks from one rerun to the next and stays
        /// within [base, 60s] (for a base up to 60s), with no overflow for any attempt.
        #[test]
        fn retry_delay_is_monotonic_and_bounded(base_ms in 0u64..120_000, attempt in 1u32..u32::MAX) {
            let base = Duration::from_millis(base_ms);
            let d = retry_delay(base, attempt);
            proptest::prop_assert!(d <= CHILD_RETRY_DELAY_MAX.max(base.min(CHILD_RETRY_DELAY_MAX)));
            proptest::prop_assert!(d >= base.min(CHILD_RETRY_DELAY_MAX));
            proptest::prop_assert!(retry_delay(base, attempt.saturating_add(1)) >= d);
        }
    }

    #[test]
    fn retry_delays_double_up_to_a_minute() {
        let s = |n| retry_delay(CHILD_RETRY_DELAY, n).as_secs();
        assert_eq!(
            [s(1), s(2), s(3), s(4), s(5), s(10)],
            [5, 10, 20, 40, 60, 60]
        );
        assert_eq!(
            retry_delay(CHILD_RETRY_DELAY, u32::MAX),
            CHILD_RETRY_DELAY_MAX
        );
    }

    #[test]
    fn transient_only_for_a_child_exit_4_through_any_context() {
        let failed = |code| {
            anyhow::Error::new(ChildFailed {
                code,
                msg: "searchdump --type=data failed".into(),
            })
        };
        assert!(is_transient_child_failure(&failed(Some(4))));
        assert!(is_transient_child_failure(
            &failed(Some(4)).context("part 1 (a.part-1.json)")
        ));
        assert_eq!(
            format!("{}", failed(Some(4))),
            "searchdump --type=data failed"
        );
        assert!(!is_transient_child_failure(&failed(Some(1))));
        assert!(
            !is_transient_child_failure(&failed(None)),
            "killed by a signal"
        );
        assert!(!is_transient_child_failure(&anyhow!("exit status: 4")));
    }

    /// N01: true once `pid` has exited (gone, or a zombie waiting for its new parent).
    #[cfg(target_os = "linux")]
    async fn gone(pid: &str) -> bool {
        for _ in 0..40 {
            match fs::read_to_string(format!("/proc/{pid}/stat")) {
                Err(_) => return true,
                Ok(st)
                    if st
                        .rsplit(')')
                        .next()
                        .is_some_and(|r| r.trim_start().starts_with('Z')) =>
                {
                    return true;
                }
                Ok(_) => tokio::time::sleep(Duration::from_millis(50)).await,
            }
        }
        false
    }

    /// N01: the child's whole process group is signalled, so what it started stops too: on
    /// SIGTERM, and on the SIGKILL after the grace time when everything ignores SIGTERM.
    #[cfg(target_os = "linux")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn cancel_signals_the_childs_process_group() {
        let d = tempfile::tempdir().unwrap();
        for (n, (body, grace, how)) in [
            ("sleep 30 &\necho $! > {pidfile}\nwait", 5_000, "SIGTERM"),
            (
                "trap '' TERM\n(trap '' TERM; exec sleep 30) &\necho $! > {pidfile}\nwait",
                300,
                "SIGKILL",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let pidfile = d.path().join(format!("grandchild-{n}.pid"));
            let body = body.replace("{pidfile}", &pidfile.display().to_string());
            let r = Arc::new(script_runner(d.path(), &body, Duration::from_millis(grace)));
            let task = {
                let r = r.clone();
                tokio::spawn(async move { r.run("idx", "data", "in", "out", &[]).await })
            };
            let mut grandchild = String::new();
            for _ in 0..50 {
                tokio::time::sleep(Duration::from_millis(50)).await;
                grandchild = fs::read_to_string(&pidfile)
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                if !grandchild.is_empty() {
                    break;
                }
            }
            assert!(
                !grandchild.is_empty(),
                "{how}: the script never started its grandchild"
            );
            assert_eq!(
                r.live.lock().unwrap().len(),
                1,
                "{how}: the running child's group is known"
            );
            r.cancel.cancel();
            let err = tokio::time::timeout(Duration::from_secs(8), task)
                .await
                .expect("stopped")
                .unwrap()
                .unwrap_err();
            assert!(format!("{err:#}").contains(how), "{how}: {err:#}");
            assert!(
                gone(&grandchild).await,
                "{how}: grandchild {grandchild} still runs"
            );
            assert!(
                r.live.lock().unwrap().is_empty(),
                "{how}: no group left once it returned"
            );
        }
    }

    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn cancel_stops_a_running_child_with_sigterm_then_sigkill() {
        let d = tempfile::tempdir().unwrap();
        // exits on SIGTERM
        let r = Arc::new(script_runner(
            d.path(),
            "exec sleep 30",
            Duration::from_secs(5),
        ));
        let started = Instant::now();
        let task = {
            let r = r.clone();
            tokio::spawn(async move { r.run("idx", "data", "in", "out", &[]).await })
        };
        tokio::time::sleep(Duration::from_millis(300)).await;
        r.cancel.cancel();
        let err = tokio::time::timeout(Duration::from_secs(4), task)
            .await
            .expect("stopped within the grace period")
            .unwrap()
            .unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("interrupted") && msg.contains("SIGTERM"),
            "{msg}"
        );
        assert!(
            started.elapsed() < Duration::from_secs(4),
            "{:?}",
            started.elapsed()
        );
        // ignores SIGTERM: killed once the (short) grace period ends
        let r = Arc::new(script_runner(
            d.path(),
            "trap '' TERM\nexec sleep 30",
            Duration::from_millis(300),
        ));
        let task = {
            let r = r.clone();
            tokio::spawn(async move { r.run("idx", "data", "in", "out", &[]).await })
        };
        tokio::time::sleep(Duration::from_millis(300)).await;
        r.cancel.cancel();
        let err = tokio::time::timeout(Duration::from_secs(4), task)
            .await
            .expect("killed after the grace period")
            .unwrap()
            .unwrap_err();
        assert!(format!("{err:#}").contains("SIGKILL"), "{err:#}");
        // a cancelled runner starts nothing new
        let err = r.run("idx", "data", "in", "out", &[]).await.unwrap_err();
        assert_eq!(format!("{err:#}"), "interrupted");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_failed_child_reports_its_log_tail() {
        let d = tempfile::tempdir().unwrap();
        let r = script_runner(
            d.path(),
            "echo \"args: $*\"\necho boom-line >&2\nexit 3",
            CHILD_GRACE,
        );
        let err = r
            .run("idx", "mapping", "http://in/idx", "/tmp/out.json", &[])
            .await
            .unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("searchdump --type=mapping failed"), "{msg}");
        assert!(msg.contains("boom-line"), "{msg}");
        assert!(
            msg.contains("--type=mapping") && msg.contains("--overwrite"),
            "{msg}"
        );
        assert!(d.path().join("idx.mapping.log").is_file());
        r.run("idx", "data", "in", "out", &[]).await.unwrap_err();
        // success
        let ok = script_runner(d.path(), "exit 0", CHILD_GRACE);
        ok.run("idx", "data", "in", "out", &[]).await.unwrap();
    }

    /// 1.1-8: 16 sleeping children on a 2-thread runtime do not starve other tasks (with
    /// `block_in_place` every child held a runtime thread).
    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn many_children_do_not_starve_the_runtime() {
        let d = tempfile::tempdir().unwrap();
        let r = Arc::new(script_runner(d.path(), "exec sleep 1", CHILD_GRACE));
        let ticks = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let ticker = {
            let ticks = ticks.clone();
            tokio::spawn(async move {
                loop {
                    tokio::time::sleep(Duration::from_millis(50)).await;
                    ticks.fetch_add(1, Ordering::Relaxed);
                }
            })
        };
        let mut set = tokio::task::JoinSet::new();
        for i in 0..16 {
            let r = r.clone();
            set.spawn(async move { r.run(&format!("i{i}"), "data", "in", "out", &[]).await });
        }
        let started = Instant::now();
        while let Some(j) = set.join_next().await {
            j.unwrap().unwrap();
        }
        let took = started.elapsed();
        ticker.abort();
        assert!(
            took < Duration::from_secs(5),
            "children ran one after another: {took:?}"
        );
        let n = ticks.load(Ordering::Relaxed);
        assert!(n >= 10, "the ticker ran {n} times in {took:?}");
    }

    /// 1.1-7: the runner passes --statsFile to data runs of searchdump and returns its counts;
    /// other runs (and a binary that is not searchdump) fall back to the log line.
    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn runner_returns_child_counts() {
        let d = tempfile::tempdir().unwrap();
        let script = r#"for a in "$@"; do
  case "$a" in
    --statsFile=*) printf '{"complete":true,"written":7,"failed":1}' > "${a#--statsFile=}" ;;
  esac
done
echo "Total Writes: 5""#;
        let mut r = script_runner(d.path(), script, CHILD_GRACE);
        r.stats = true;
        let s = r.run("idx", "data", "in", "out", &[]).await.unwrap();
        assert_eq!((s.written, s.failed), (Some(7), 1));
        assert_eq!(s.source, Some(CountSource::StatsFile));
        // not a data run: no --statsFile, the log line
        let s = r.run("idx", "mapping", "in", "out", &[]).await.unwrap();
        assert_eq!((s.written, s.source), (Some(5), Some(CountSource::LogLine)));
        r.stats = false;
        let s = r.run("idx", "data", "in", "out", &[]).await.unwrap();
        assert_eq!((s.written, s.source), (Some(5), Some(CountSource::LogLine)));
    }

    /// L4-002: each child gets its own id in `$SEARCHDUMP_CHILD_ID`; the run is recorded with
    /// it (status, exit, target index from its stats file), failures name it, and the manifest
    /// refs and `children.json` carry it. L4-001: the passphrase reaches the child only through
    /// its environment, and the overriding variables are removed.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn l4_002_child_runs_carry_their_id() {
        let d = tempfile::tempdir().unwrap();
        let script = r#"echo "id=$SEARCHDUMP_CHILD_ID pass=${SEARCHDUMP_OUTPUT_TLS_PASS:-none} shared=${SEARCHDUMP_TLS_PASS:-unset} args=$*"
for a in "$@"; do
  case "$a" in
    --statsFile=*) printf '{"complete":true,"written":3,"failed":0,"target_index":{"name":"t","uuid_final":"U1"}}' > "${a#--statsFile=}" ;;
    --type=mapping) exit 3 ;;
  esac
done
echo "Total Writes: 3""#;
        let mut r = script_runner(d.path(), script, CHILD_GRACE);
        r.stats = true;
        r.child_env = vec![(
            "SEARCHDUMP_OUTPUT_TLS_PASS".to_string(),
            "FAKE-pp-child".to_string(),
        )];
        r.child_env_remove = vec!["SEARCHDUMP_TLS_PASS".to_string()];
        r.run("idx", "data", "in", "out", &[]).await.unwrap();
        let e = r
            .run("idx", "mapping", "in", "out", &[])
            .await
            .unwrap_err()
            .to_string();
        let runs = r.runs.lock().unwrap().clone();
        assert_eq!(runs.len(), 2);
        let (ok, bad) = (&runs[0], &runs[1]);
        assert_eq!(uuid::Uuid::parse_str(&ok.id).unwrap().get_version_num(), 4);
        assert_ne!(ok.id, bad.id);
        assert_eq!((ok.status.as_str(), bad.status.as_str()), ("ok", "failed"));
        assert_eq!(ok.target_index.as_ref().unwrap()["uuid_final"], "U1");
        assert!(bad.target_index.is_none());
        assert!(e.contains(&format!("child {}", bad.id)), "{e}");
        let log = fs::read_to_string(&ok.log).unwrap();
        assert!(log.contains(&format!("id={}", ok.id)), "{log}");
        assert!(log.contains("pass=FAKE-pp-child"), "{log}");
        assert!(log.contains("shared=unset"), "{log}");
        assert!(
            !log.split("args=").nth(1).unwrap().contains("FAKE"),
            "{log}"
        );
        let refs = r.refs_for("idx");
        assert_eq!(refs.len(), 2);
        assert_eq!(
            (refs[0].step.as_str(), refs[0].id.as_str()),
            ("data", ok.id.as_str())
        );
        assert!(r.refs_for("other").is_empty());
        let report = r.save_runs().unwrap();
        let back: Vec<ChildRun> =
            serde_json::from_str(&fs::read_to_string(report).unwrap()).unwrap();
        assert_eq!(back, runs);
        assert!(!serde_json::to_string(&back).unwrap().contains("FAKE"));
    }
}

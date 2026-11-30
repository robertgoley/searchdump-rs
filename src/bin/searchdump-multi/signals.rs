//! N01 (1.5): SIGINT, SIGTERM and SIGHUP for the multi parent, like `searchdump`'s
//! `src/signals.rs`.
//!
//! The first signal while a run is active ([`Interrupt::activate`]) records the signal, sets
//! `cancelled` and cancels the token: no new step starts, every running child's process group
//! gets SIGTERM and, after the grace time, SIGKILL ([`stop_child`](crate::child::stop_child)).
//! The run then reports, saves the manifest and the child-run report as after Ctrl-C, and exits
//! 128 + the signal (130 / 143 / 129).
//!
//! A second signal, or a signal while no run is active, force-quits: the process groups of the
//! children still running get SIGKILL and the process exits 128 + the signal at once.
//!
//! The handlers are installed when the run starts, so the parent also stops on SIGTERM when it
//! is PID 1 in a container (PID 1 ignores a signal it has no handler for).

use crate::child::CHILD_GRACE;
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use tokio_util::sync::CancellationToken;

pub(crate) const SIGHUP: i32 = 1;
pub(crate) const SIGINT: i32 = 2;
pub(crate) const SIGTERM: i32 = 15;

pub(crate) fn name(sig: i32) -> &'static str {
    match sig {
        SIGHUP => "SIGHUP",
        SIGTERM => "SIGTERM",
        _ => "SIGINT",
    }
}

/// Process groups of the running children (a child leads its own group, so the id is its pid).
pub(crate) type LiveGroups = Arc<Mutex<BTreeSet<u32>>>;

/// The run's interruption state, shared with the child runner.
#[derive(Clone)]
pub(crate) struct Interrupt {
    pub(crate) cancelled: Arc<AtomicBool>,
    pub(crate) cancel: CancellationToken,
    /// The signal received (2, 15 or 1); 0 while none.
    pub(crate) signal: Arc<AtomicI32>,
    /// While true, a first signal cancels the run instead of force-quitting.
    pub(crate) active: Arc<AtomicBool>,
    pub(crate) live: LiveGroups,
}

impl Interrupt {
    fn new() -> Self {
        Interrupt {
            cancelled: Arc::new(AtomicBool::new(false)),
            cancel: CancellationToken::new(),
            signal: Arc::new(AtomicI32::new(0)),
            active: Arc::new(AtomicBool::new(false)),
            live: Arc::new(Mutex::new(BTreeSet::new())),
        }
    }

    /// The process-wide state, with the signal task started on first use (idempotent). It runs
    /// before the binary probes, as the Ctrl-C task always has.
    pub(crate) fn install() -> Self {
        static STATE: OnceLock<Interrupt> = OnceLock::new();
        STATE
            .get_or_init(|| {
                let it = Interrupt::new();
                // the handlers are registered here, before anything can be interrupted
                let mut signals = Signals::new();
                let task = it.clone();
                tokio::spawn(async move {
                    let sig = signals.next().await;
                    task.signal.store(sig, Ordering::SeqCst);
                    if !task.active.load(Ordering::SeqCst) {
                        task.force_quit(sig, false);
                    }
                    eprintln!("{}", first_signal_message(sig));
                    task.cancelled.store(true, Ordering::SeqCst);
                    task.cancel.cancel();
                    let again = signals.next().await;
                    task.force_quit(again, true);
                });
                it
            })
            .clone()
    }

    /// Marks the run active until the guard drops: a first signal then cancels the run.
    pub(crate) fn activate(&self) -> ActiveGuard {
        self.active.store(true, Ordering::SeqCst);
        ActiveGuard(self.active.clone())
    }

    /// The signal that cancelled the run, if any.
    pub(crate) fn received(&self) -> Option<i32> {
        match self.signal.load(Ordering::SeqCst) {
            0 => None,
            n => Some(n),
        }
    }

    fn force_quit(&self, sig: i32, during_stop: bool) -> ! {
        let groups: Vec<u32> = self
            .live
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .copied()
            .collect();
        for g in &groups {
            kill_group_blocking("KILL", *g);
        }
        if during_stop {
            eprintln!(
                "force-quit by {} before the running steps stopped; {} child process group(s) killed (SIGKILL); the manifest may not record them",
                name(sig),
                groups.len()
            );
        } else {
            eprintln!("interrupted by {}", name(sig));
        }
        std::process::exit(128 + sig);
    }
}

/// See [`Interrupt::activate`].
pub(crate) struct ActiveGuard(Arc<AtomicBool>);

impl Drop for ActiveGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// The line printed on the first signal.
pub(crate) fn first_signal_message(sig: i32) -> String {
    format!(
        "interrupted: stopping running steps (SIGTERM, SIGKILL after {}s), starting no new ones ({} received; send it again to force-quit)",
        CHILD_GRACE.as_secs(),
        name(sig)
    )
}

/// The exit status of a run stopped by `sig`: 128 + the signal number.
pub(crate) fn exit_status(sig: i32) -> i32 {
    128 + sig
}

struct Signals {
    #[cfg(unix)]
    int: Option<tokio::signal::unix::Signal>,
    #[cfg(unix)]
    term: Option<tokio::signal::unix::Signal>,
    #[cfg(unix)]
    hup: Option<tokio::signal::unix::Signal>,
}

impl Signals {
    fn new() -> Self {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{SignalKind, signal};
            let reg = |k: SignalKind, what: &str| match signal(k) {
                Ok(s) => Some(s),
                Err(e) => {
                    eprintln!("warning: cannot handle {what}: {e}");
                    None
                }
            };
            Signals {
                int: reg(SignalKind::interrupt(), "SIGINT"),
                term: reg(SignalKind::terminate(), "SIGTERM"),
                hup: reg(SignalKind::hangup(), "SIGHUP"),
            }
        }
        #[cfg(not(unix))]
        Signals {}
    }

    async fn next(&mut self) -> i32 {
        #[cfg(unix)]
        {
            async fn recv(s: &mut Option<tokio::signal::unix::Signal>) {
                match s {
                    Some(s) => {
                        if s.recv().await.is_none() {
                            std::future::pending::<()>().await;
                        }
                    }
                    None => std::future::pending::<()>().await,
                }
            }
            tokio::select! {
                _ = recv(&mut self.int) => SIGINT,
                _ = recv(&mut self.term) => SIGTERM,
                _ = recv(&mut self.hup) => SIGHUP,
            }
        }
        #[cfg(not(unix))]
        {
            if tokio::signal::ctrl_c().await.is_err() {
                std::future::pending::<()>().await;
            }
            SIGINT
        }
    }
}

/// `kill -SIG -- -GROUP` through `kill(1)` (this binary forbids unsafe code, so no
/// `libc::kill`). Elsewhere there are no process groups; the child is killed directly.
pub(crate) async fn kill_group(sig: &str, group: u32) {
    #[cfg(unix)]
    {
        let _ = tokio::process::Command::new("kill")
            .args(group_kill_args(sig, group))
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .await;
    }
    #[cfg(not(unix))]
    let _ = (sig, group);
}

/// [`kill_group`] from a context that cannot await (the force-quit path).
fn kill_group_blocking(sig: &str, group: u32) {
    #[cfg(unix)]
    {
        let _ = std::process::Command::new("kill")
            .args(group_kill_args(sig, group))
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
    #[cfg(not(unix))]
    let _ = (sig, group);
}

/// `-SIG -- -GROUP`: a negative pid names the process group.
pub(crate) fn group_kill_args(sig: &str, group: u32) -> [String; 3] {
    [format!("-{sig}"), "--".into(), format!("-{group}")]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_statuses_and_messages() {
        assert_eq!(
            [name(SIGINT), name(SIGTERM), name(SIGHUP)],
            ["SIGINT", "SIGTERM", "SIGHUP"]
        );
        assert_eq!(
            [
                exit_status(SIGINT),
                exit_status(SIGTERM),
                exit_status(SIGHUP)
            ],
            [130, 143, 129]
        );
        let m = first_signal_message(SIGTERM);
        // the words the 1.4 Ctrl-C test (l4_s00) and users already look for
        assert!(
            m.starts_with("interrupted: stopping running steps (SIGTERM, SIGKILL after 5s)"),
            "{m}"
        );
        assert!(
            m.contains("(SIGTERM received; send it again to force-quit)"),
            "{m}"
        );
        assert!(first_signal_message(SIGHUP).contains("SIGHUP received"));
    }

    #[test]
    fn group_kill_targets_the_process_group() {
        assert_eq!(group_kill_args("TERM", 4242), ["-TERM", "--", "-4242"]);
        assert_eq!(group_kill_args("KILL", 7), ["-KILL", "--", "-7"]);
    }

    #[test]
    fn the_active_guard_scopes_cancellation() {
        let it = Interrupt::new();
        assert!(!it.active.load(Ordering::SeqCst));
        {
            let _g = it.activate();
            assert!(it.active.load(Ordering::SeqCst));
        }
        assert!(!it.active.load(Ordering::SeqCst));
        assert_eq!(it.received(), None);
        it.signal.store(SIGHUP, Ordering::SeqCst);
        assert_eq!(it.received(), Some(SIGHUP));
    }
}

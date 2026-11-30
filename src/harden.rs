//! N13 (1.5): process hardening at start-up, for `searchdump` and `searchdump-multi`.
//!
//! * `RLIMIT_CORE=0` (soft and hard): a crash writes no core file, which would hold the
//!   credentials in memory (`security/findings/2026-11-02-secret-exposure.md`).
//! * Linux: `PR_SET_DUMPABLE=0`: other processes of the same user cannot attach a debugger
//!   (ptrace) or read this process's memory and environment through `/proc/PID/`.
//!
//! Both through rustix's safe API (this crate forbids unsafe code). Best effort: a failure is a
//! warning, never an error. Other platforms do nothing.

/// Applies the hardening; returns a warning per step that failed (to log once logging is up).
pub fn harden_process() -> Vec<String> {
    #[allow(unused_mut)]
    let mut warnings = Vec::new();
    #[cfg(unix)]
    {
        use rustix::process::{Resource, Rlimit, setrlimit};
        let none = Rlimit {
            current: Some(0),
            maximum: Some(0),
        };
        if let Err(e) = setrlimit(Resource::Core, none) {
            warnings.push(format!(
                "could not disable core dumps (RLIMIT_CORE=0): {e}; a crash may write credentials to a core file"
            ));
        }
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        use rustix::process::{DumpableBehavior, set_dumpable_behavior};
        if let Err(e) = set_dumpable_behavior(DumpableBehavior::NotDumpable) {
            warnings.push(format!(
                "could not mark the process non-dumpable (PR_SET_DUMPABLE=0): {e}; other processes of this user may read its memory"
            ));
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs in a child process of the test binary, so the test process itself stays dumpable.
    #[test]
    #[cfg(target_os = "linux")]
    fn hardening_applies_in_a_child_process() {
        if std::env::var_os("SEARCHDUMP_HARDEN_CHILD").is_some() {
            assert!(harden_process().is_empty());
            let limits = std::fs::read_to_string("/proc/self/limits").unwrap();
            let core = limits
                .lines()
                .find(|l| l.starts_with("Max core file size"))
                .unwrap();
            let v: Vec<&str> = core.split_whitespace().collect();
            assert_eq!(&v[4..6], ["0", "0"], "{core}");
            assert_eq!(
                rustix::process::dumpable_behavior().unwrap(),
                rustix::process::DumpableBehavior::NotDumpable
            );
            // twice is harmless
            assert!(harden_process().is_empty());
            return;
        }
        let exe = std::env::current_exe().unwrap();
        let o = std::process::Command::new(exe)
            .args([
                "--exact",
                "harden::tests::hardening_applies_in_a_child_process",
                "--nocapture",
            ])
            .env("SEARCHDUMP_HARDEN_CHILD", "1")
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
        assert!(String::from_utf8_lossy(&o.stdout).contains("1 passed"));
    }
}

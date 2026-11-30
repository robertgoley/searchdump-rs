//! N13 (1.5): basic-auth passwords from a file or stdin, kept off the command line (`ps`,
//! `/proc/PID/cmdline`, shell history).
//!
//! `--input-password-file FILE` (alias `--password-file`) / `--output-password-file FILE` and
//! `--input-password-stdin` (alias `--password-stdin`) / `--output-password-stdin` stand in for
//! `--input-password` / `--output-password`: same precedence (`--httpAuthFile` still wins, then
//! these, then the URL, then the environment). The value is the file or stdin without its
//! trailing CR/LF; it must be one non-empty line.
//!
//! Stdin is read only when it is not a terminal (there is no interactive prompt; a terminal
//! would echo the password), by one flag only, and never together with `--input=$` (data from
//! stdin). clap rejects a stdin or file flag together with the other password flags of that side.
//! The read buffers are wiped once copied (`zeroize`).

use crate::cli::Cli;
use crate::usage;
use anyhow::{Context, Result};
use std::io::{IsTerminal, Read};
use zeroize::Zeroizing;

/// The most a password file or stdin may hold.
const MAX_LEN: u64 = 64 * 1024;

/// Fills `input_password` / `output_password` from the file and stdin flags.
pub fn load(cli: &mut Cli) -> Result<()> {
    let stdin_flags = [
        (cli.input_password_stdin, "--input-password-stdin"),
        (cli.output_password_stdin, "--output-password-stdin"),
    ];
    if let Some((_, flag)) = stdin_flags.iter().find(|(on, _)| *on) {
        if cli.input == "$" {
            return Err(usage(format!(
                "{flag} reads the password from stdin, which --input=$ reads the data from; use --{}-password-file or $SEARCHDUMP_{}_PASSWORD",
                side(flag),
                side(flag).to_uppercase()
            )));
        }
        if std::io::stdin().is_terminal() {
            return Err(usage(format!(
                "{flag} reads a password piped in, but stdin is a terminal (there is no prompt); pipe it in (printf '%s' \"$PW\" | searchdump ... {flag}), or use --{}-password-file",
                side(flag)
            )));
        }
        let mut buf = Zeroizing::new(Vec::new());
        std::io::stdin()
            .lock()
            .take(MAX_LEN + 1)
            .read_to_end(&mut buf)
            .with_context(|| format!("{flag}: read stdin"))?;
        let pw = one_line(&buf, flag)?;
        set(cli, flag, pw);
    }
    for (path, flag) in [
        (cli.input_password_file.clone(), "--input-password-file"),
        (cli.output_password_file.clone(), "--output-password-file"),
    ] {
        let Some(path) = path else { continue };
        let mut buf = Zeroizing::new(Vec::new());
        std::fs::File::open(&path)
            .and_then(|f| f.take(MAX_LEN + 1).read_to_end(&mut buf))
            .with_context(|| format!("{flag}: read '{path}'"))?;
        #[cfg(unix)]
        if let Ok(meta) = std::fs::metadata(&path) {
            use std::os::unix::fs::PermissionsExt;
            if meta.permissions().mode() & 0o004 != 0 {
                // logged once logging is set up (the caller registers the password first)
                WARNINGS.lock().unwrap_or_else(|e| e.into_inner()).push(format!(
                    "{flag} '{path}' is readable by every user on this machine (mode {:o}); restrict it with: chmod 600 '{path}'",
                    meta.permissions().mode() & 0o7777
                ));
            }
        }
        let pw = one_line(&buf, flag)?;
        set(cli, flag, pw);
    }
    Ok(())
}

static WARNINGS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Warnings from [`load`] (world-readable password files), taken once.
pub fn take_warnings() -> Vec<String> {
    std::mem::take(&mut *WARNINGS.lock().unwrap_or_else(|e| e.into_inner()))
}

fn side(flag: &str) -> &'static str {
    if flag.starts_with("--output") {
        "output"
    } else {
        "input"
    }
}

fn set(cli: &mut Cli, flag: &str, pw: String) {
    let slot = if side(flag) == "output" {
        &mut cli.output_password
    } else {
        &mut cli.input_password
    };
    // never reached: clap makes these flags conflict with the plain password flag
    if let Some(mut old) = slot.replace(pw) {
        zeroize::Zeroize::zeroize(&mut old);
    }
}

/// The password in `buf`: UTF-8, trailing CR/LF removed, one non-empty line, at most
/// [`MAX_LEN`] bytes.
fn one_line(buf: &[u8], flag: &str) -> Result<String> {
    if buf.len() as u64 > MAX_LEN {
        return Err(usage(format!(
            "{flag}: more than {MAX_LEN} bytes; expected one line holding the password"
        )));
    }
    let text = std::str::from_utf8(buf)
        .map_err(|_| usage(format!("{flag}: the password is not valid UTF-8")))?;
    let pw = text.trim_end_matches(['\r', '\n']);
    if pw.is_empty() {
        return Err(usage(format!("{flag}: the password is empty")));
    }
    if pw.contains(['\r', '\n']) {
        return Err(usage(format!(
            "{flag}: more than one line; expected one line holding the password"
        )));
    }
    Ok(pw.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_strips_the_line_end_only() {
        let f = "--input-password-file";
        assert_eq!(one_line(b"FAKE-pw \t\n", f).unwrap(), "FAKE-pw \t");
        assert_eq!(one_line(b"FAKE-pw\r\n", f).unwrap(), "FAKE-pw");
        assert_eq!(one_line(b"  FAKE pw", f).unwrap(), "  FAKE pw");
        assert_eq!(one_line("FAKE-é:@%".as_bytes(), f).unwrap(), "FAKE-é:@%");
        for (bad, why) in [
            (&b""[..], "empty"),
            (b"\n", "empty"),
            (b"a\nb\n", "more than one line"),
            (b"\xff\xfe", "UTF-8"),
        ] {
            let e = one_line(bad, f).unwrap_err();
            assert!(e.downcast_ref::<crate::UsageError>().is_some());
            assert!(format!("{e}").contains(why), "{e}");
        }
        let big = vec![b'a'; MAX_LEN as usize + 1];
        assert!(format!("{}", one_line(&big, f).unwrap_err()).contains("more than 65536 bytes"));
    }

    #[test]
    fn sides() {
        assert_eq!(side("--input-password-stdin"), "input");
        assert_eq!(side("--output-password-file"), "output");
    }
}

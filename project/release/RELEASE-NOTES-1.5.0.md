# searchdump-rs 1.5.0 release notes

Status: **released 2026-11-30** (tag `v1.5.0`). Headline: **multi reliability and operability**. The full list is in
[`CHANGELOG.md`](../../CHANGELOG.md) under **1.5.0**.

## Disclaimer

searchdump-rs is provided **as is, without warranty of any kind**, as set out in its
[MIT license](../../LICENSE). See [Disclaimer](../../README.md#disclaimer). Try it on a non-production cluster first
and verify every backup independently (restore it, compare counts) before relying on it.

## Upgrade

- Binaries: replace the 1.4.0 tarball with `searchdump-rs-1.5.0-<target>.tar.gz` (checksums and provenance as before).
- Images: `ghcr.io/robertgoley/searchdump-rs:1.5.0` (= `:1.5.0-dhi-debian` = `:latest`), or the other types
  (`:1.5.0-dhi-alpine`, `:1.5.0-dhi-static`, `:1.5.0-public`, `:1.5.0-alpine`).
- No option was removed or renamed. One behaviour change: `searchdump-multi` now stops cleanly on SIGTERM and SIGHUP
  (like Ctrl-C) and exits 143 / 129 instead of dying at once and leaving its children running; scripts or
  orchestrators that relied on the old exit status should expect 128 + the signal.

## What changed

- **`searchdump-multi` signals:** SIGTERM and SIGHUP are handled like Ctrl-C: no new step starts, each running child's
  process group gets SIGTERM, then SIGKILL after 5 seconds, the manifest and `LOGDIR/children.json` record the
  stopped steps, and the exit status is 128 + the signal. It works as PID 1 in a container, so `docker stop` /
  Kubernetes no longer wait out their timeout. A second signal force-quits.
- **`searchdump-multi --retryChildren N`** (opt-in, at most 10): a child that exits 4 (transient, rerun-safe) is run
  again with back-off (5 s, doubling, at most 60 s), each rerun with its own log and `children.json` entry. With
  retries on, a run whose failures were all transient exits 4.
- **Passwords out of `ps` and shell history:** `--input-password-file` (alias `--password-file`),
  `--output-password-file`, `--input-password-stdin` (alias `--password-stdin`) and `--output-password-stdin` for
  `searchdump`. `searchdump-multi` keeps using `--httpAuthFile` or the environment, which its children inherit.
- **Process hardening:** no core dumps (`RLIMIT_CORE=0`) and not dumpable (`PR_SET_DUMPABLE=0`) for both binaries;
  password buffers are wiped after parsing.
- **Fixed:** a hostile child stats file can no longer overflow `searchdump-multi`'s document count (found by the
  new fuzz targets).
- **Dependencies:** semver-compatible refresh, including libzstd 1.6.0 (zstd-sys 2.2.0); supply-chain gates (cargo
  vet, cargo deny, geiger, build-time inventory, publishers) updated and documented in `docs/SUPPLY-CHAIN.md`.
- **Images:** newest base digests; maintainer scripts of upgraded libc packages removed like the other dpkg scripts.
- **Testing:** fuzz targets for `searchdump-multi`'s inputs, a nightly fuzz job, property tests for the page and bulk
  sizing, and two flaky tests made robust.

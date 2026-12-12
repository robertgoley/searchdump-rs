# searchdump-rs 1.5.2 release notes

Status: **to be released** (tag `v1.5.2`). Patch on top of 1.5.1 for dependency security fixes;
command-line behaviour, sizing and output formats are unchanged. The full list is in
[`CHANGELOG.md`](../../CHANGELOG.md) under **1.5.2**.

## Disclaimer

searchdump-rs is provided **as is, without warranty of any kind**, as set out in its
[MIT license](../../LICENSE). See [Disclaimer](../../README.md#disclaimer). Try it on a non-production cluster first
and verify every backup independently (restore it, compare counts) before relying on it.

## Upgrade

- crates.io: `cargo install searchdump-rs --locked` (or `cargo binstall searchdump-rs`) installs 1.5.2.
  1.5.1's lock file pins `serde_json` 1.0.154, which has open advisories; upgrade.
- Binaries: replace the 1.5.1 tarball with `searchdump-rs-1.5.2-<target>.tar.gz` (checksums and provenance as before).
- Images: `ghcr.io/robertgoley/searchdump-rs:1.5.2` (= `:1.5.2-dhi-debian` = `:latest`), or the other types
  (`:1.5.2-dhi-alpine`, `:1.5.2-dhi-static`, `:1.5.2-public`, `:1.5.2-alpine`).

## What changed

- **Security:** `serde_json` 1.0.157 (RUSTSEC-2026-0649, -0650 and -0659 on 1.0.154), and
  `serde`/`serde_core`/`serde_derive` 1.0.230 (1.0.229 was yanked).
- **JSON parser:** `sonic-rs` 0.5.12. 0.5.10 hit a debug assertion on search responses with an
  escaped object key before a nested lookup (the nightly fuzz failure since 2026-12-01). Release
  builds of 1.5.1 and earlier were not affected; a regression test now covers the case.
- **Images:** refreshed dhi.io runtime bases. Three `dhi-debian` High CVEs with no Debian fix yet
  (CVE-2026-148636 in perl-base, CVE-2026-146837 and CVE-2026-146838 in glibc) are accepted and
  documented in [`SECURITY-CVE.md`](../../SECURITY-CVE.md); none is reachable from searchdump.
- **docs.rs:** crate-level documentation and Linux-only docs.rs builds. The library target is an
  implementation detail; the command line is the supported interface.
- The toolchain stays at Rust 1.91.1.

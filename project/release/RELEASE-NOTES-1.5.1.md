# searchdump-rs 1.5.1 release notes

Status: **to be released** (tag `v1.5.1`). Patch on top of 1.5.0 for crates.io readiness;
command-line behaviour, sizing and output formats are unchanged. The full list is in
[`CHANGELOG.md`](../../CHANGELOG.md) under **1.5.1**.

## Disclaimer

searchdump-rs is provided **as is, without warranty of any kind**, as set out in its
[MIT license](../../LICENSE). See [Disclaimer](../../README.md#disclaimer). Try it on a non-production cluster first
and verify every backup independently (restore it, compare counts) before relying on it.

## Upgrade

- Binaries: replace the 1.5.0 tarball with `searchdump-rs-1.5.1-<target>.tar.gz` (checksums and provenance as before).
- Images: `ghcr.io/robertgoley/searchdump-rs:1.5.1` (= `:1.5.1-dhi-debian` = `:latest`), or the other types
  (`:1.5.1-dhi-alpine`, `:1.5.1-dhi-static`, `:1.5.1-public`, `:1.5.1-alpine`).

## What changed

- **Public README:** the top-level README now leads with install from the Linux release archives
  and the published `ghcr.io` image. The previous long reference is in
  [`docs/REFERENCE.md`](../../docs/REFERENCE.md).
- **crates.io metadata:** authors (Robert Goley and TenYears), keywords, categories, a docs.rs
  URL, an `include` list (the crate is 423 KiB compressed, under the crates.io 10 MB limit), and
  cargo-binstall hints. This tag is intended as the first crates.io publish; the crate is not
  published until that step is done separately.
- **Dependencies:** `pin-project-lite` 0.2.19, because 0.2.18 was yanked on 2026-12-02. No
  functional changes in `searchdump` or `searchdump-multi`. The toolchain stays at Rust 1.91.1.

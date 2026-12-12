# Contributing to searchdump-rs

Thanks for your interest. Bug reports, compatibility reports (a cluster version or a Node elasticdump
behaviour we get wrong), documentation fixes and pull requests are all welcome.

## Before you start

- **Bugs and feature requests:** open an issue using the templates. For security problems, follow
  [SECURITY.md](SECURITY.md) instead of opening a public issue.
- **Larger changes** (new flags, new storage backends, behaviour changes): please open an issue first so
  we can agree on the approach. searchdump follows Node elasticdump's flags and file formats; intentional
  differences are listed in [NODE-DIFFERENCES.md](NODE-DIFFERENCES.md).

## Building and testing

The toolchain is pinned in `rust-toolchain.toml` (Rust 1.100.1; the MSRV is 1.99).

```sh
cargo build --release              # target/release/searchdump and searchdump-multi
cargo fmt --check
cargo clippy --workspace --lib --bins --tests --features searchdump-rs/load -- -D warnings
cargo nextest run --workspace --profile unit       # or: cargo test
cargo nextest run --workspace --profile contract
```

Integration tests run against real Elasticsearch and OpenSearch containers with rootless podman
(`scripts/it/run.sh <profile>`; profiles and pinned images are listed in
[docs/internal/TESTING-MATRIX.md](docs/internal/TESTING-MATRIX.md)). CI runs a subset on every pull
request and the full matrix nightly, so you don't need to run all of it locally.

## Pull requests

- Keep each pull request focused on one change, with tests for behaviour changes and a
  [CHANGELOG.md](CHANGELOG.md) line for anything user-visible.
- CI must pass: formatting, clippy, unit and contract tests, the integration subset, and the supply-chain
  gates (`cargo deny`, `cargo vet`, `cargo audit`, unsafe and build-script inventories).
- **New or upgraded dependencies** need the checklist in the pull request template answered. We keep
  the dependency tree small and reviewed (see [docs/DEPENDENCY-POLICY.md](docs/DEPENDENCY-POLICY.md)).
- No `unsafe` code: the crate is `#![forbid(unsafe_code)]`.
- Code under `src/` that came from the upstream elasticdump-rs is covered by a review record
  ([docs/internal/REVIEW.md](docs/internal/REVIEW.md)); changes there get an extra look.

## License

searchdump-rs is MIT licensed ([LICENSE](LICENSE)). By contributing you agree that your contribution
is licensed under the same terms.

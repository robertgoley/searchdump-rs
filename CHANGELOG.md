# Changelog

All notable changes to searchdump-rs. Versions follow [Semantic Versioning](https://semver.org/);
a version with a hyphen (`1.0.0-beta1`) is a pre-release. The release workflow
(`.github/workflows/release.yml`) uses the section for a version as the release notes of its draft
GitHub release.

## Unreleased (1.6.0)

Not released; work in progress on the local `release/1.6.0` branch.

### Changed

- Rust toolchain 1.100.1 (`rust-toolchain.toml`, CI; was 1.91.1). Minimum supported Rust (`rust-version`) 1.99
  (was 1.91): OpenDAL 0.60 needs 1.95, and 1.99 is the oldest Rust in the container builders.
- Public container builders `rust:1.100.1-trixie` and `rust:1.100.1-alpine3.24` (the dhi.io builders stay on
  1.99.x until their 1.100.1 digests are resolved).
- OpenDAL 0.60.0 (from 0.59.5). Every storage operator gets an explicit Tokio executor (0.60 has no implicit one).
- `sftp://` now uses OpenDAL's built-in pure-Rust SSH client (`russh`, `russh-sftp`) instead of the system OpenSSH
  `ssh` binary; the `openssh` / `openssh-sftp-*` crates are gone, and `sftp://` no longer needs `ssh` on `PATH`.
- Container images no longer install the OpenSSH client (`openssh-client` on Debian-based images,
  `openssh-client-default` on Alpine-based ones; owner decision 2026-12-12, t161u). `sftp://` works in every image
  type, including the shell-less `dhi-static`. The OpenSSH and Kerberos CVE ignore rules for the Debian images
  (`docker/grype-ignore.yaml`, `docker/grype-ignore.dhi-debian.yaml`, `docker/trivyignore.dhi-debian.yaml`) are
  removed, and `scripts/test-image.sh` now checks that no image ships `ssh`.
- Dependency refresh: `rustls` 0.23.49, `tokio` 1.54.2, `http` 1.6.0, `hyper` 1.13.1, `env_logger` 0.11.13,
  `console` 0.16.8, `bytesize` 2.7.1, `memchr` 2.8.4, `tikv-jemallocator` 0.8 (feature `jemalloc`), and the rest of
  `cargo update`. `edgen` keeps `rand` 0.8 / `rand_chacha` 0.3 so seeded output stays byte-identical.
- Supply chain: `aws-lc-sys` (AWS-LC, C/asm) joins the native-code allow-list; it comes with `russh`'s default
  crypto backend and only with the `opendal-sftp` feature (on by default). The cluster TLS client stays on ring.

### Regression (SFTP)

- The built-in SSH client does not read `~/.ssh/config` (`Host` aliases, `ProxyJump` / `ProxyCommand`,
  `IdentityFile`) and does not support SSH certificates. Workaround for jump hosts: a local port forward
  (`ssh -N -L 2222:sftp.internal:22 jump.example.com`, then `sftp://USER@127.0.0.1:2222/PATH`). Passphrase-protected
  keys must be loaded into ssh-agent. See docs/REFERENCE.md, "Object storage and SFTP".

### Performance / Testing

- kvmsvr1 Suite A/B/C results for 1.4.0 and 1.5.0 against Node elasticdump 6.125.1
  ([`results/local/relcmp-20261211/`](results/local/relcmp-20261211/), L5-030, 2026-12-11/12). Suite A, 16 engines:
  median vs Node 1.89× (1.4.0) and 1.92× (1.5.0); 1.5.0 vs 1.4.0 median 1.00×; no case slower than Node; five cases
  more than 25% slower than 1.4.0 (listed in `REPORT-EXTRA.md`). Suite B (low memory): Node 24/56, 1.4.0 54/56
  (es861/384m dump fat, node down), 1.5.0 56/56. Suite C (ES 7.17.29, 2M docs), vs unsliced Node: scroll
  `--slices 2` 3.60× / 3.73×, PIT `--slices 16` 15.01× / 15.39× (1.4.0 / 1.5.0).

## 1.5.2

Release date: 2026-12-12 (tag `v1.5.2`, to be released). Patch on top of 1.5.1: dependency security fixes;
command-line behaviour, sizing and output formats are unchanged. User-facing notes:
[`project/release/RELEASE-NOTES-1.5.2.md`](project/release/RELEASE-NOTES-1.5.2.md).

### Disclaimer

searchdump-rs is provided "as is", without warranty of any kind, as stated in the MIT license
(the same warranty disclaimer as the elasticdump-rs code it derives from; Node elasticdump,
whose behaviour it follows, has the equivalent disclaimer in Apache-2.0, sections 7 and 8).
The authors are not liable for any damage from its use, including data loss, corruption,
downtime or service disruption, in production or elsewhere. Test in a non-production environment
first, and verify every backup and restore yourself (restore it, compare document counts) before
you rely on it. See [Disclaimer](README.md#disclaimer).

### Security

- `serde_json` 1.0.157 (from 1.0.154: RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659).
- `serde`, `serde_core`, `serde_derive` 1.0.230; 1.0.229 was yanked.
- `sonic-rs` 0.5.12 (from 0.5.10). 0.5.10's `get_many` tripped a debug assertion when a
  response had an escaped object key before a nested lookup; this was the nightly `extract_batch`
  fuzz failure since 2026-12-01. Release builds were not affected (the assertion is compiled
  out and the parsed values were correct). Regression test
  `extract_batch_metadata_survives_escaped_keys_before_nested_lookups`.
- Container images: refreshed dhi.io runtime bases (`dhi.io/debian-base:trixie-debian13-dev`
  `88e81eeb…`, `dhi.io/alpine-base:3.24-alpine3.24-dev` `bddc9927…`). Three High CVEs in the
  `dhi-debian` image have no Debian fix yet and are accepted with scoped scanner rules until one is
  published: CVE-2026-148636 (perl-base), CVE-2026-146837 and CVE-2026-146838 (glibc); none is
  reachable from searchdump. See [`SECURITY-CVE.md`](SECURITY-CVE.md).

### Changed

- docs.rs: crate-level documentation (the library is an implementation detail; the command
  line is the supported interface), docs.rs builds default features on Linux only, and the
  rustdoc link warnings are fixed.
- The published crate no longer includes `rust-toolchain.toml` (MSRV stays `rust-version = "1.91"`).
- Repository layout: internal test logs and notes moved to [`docs/internal/`](docs/internal/)
  (`TESTING-*.md`, `FEATURES-TODO.md`, `REVIEW.md`), `start-local-testing.sh` to `scripts/dev/`,
  old agent hand-off and planning files removed from `project/`; added [`SECURITY.md`](SECURITY.md),
  [`CONTRIBUTING.md`](CONTRIBUTING.md) and issue templates.

### Tests

- `l4_003_page_bytes_caps_dump_pages` waits until index stats report a realistic store size
  (>= 2 KB per document) before sizing, after a CI run on OpenSearch (secure) saw ~1 KB per
  document right after the flush and took the adaptive downshift path instead.

## 1.5.1

Release date: 2026-12-05 (tag `v1.5.1`). Patch release for crates.io readiness; no behaviour
changes in `searchdump` or `searchdump-multi`. User-facing notes:
[`project/release/RELEASE-NOTES-1.5.1.md`](project/release/RELEASE-NOTES-1.5.1.md).

### Disclaimer

searchdump-rs is provided "as is", without warranty of any kind, as stated in the MIT license
(the same warranty disclaimer as the elasticdump-rs code it derives from; Node elasticdump,
whose behaviour it follows, has the equivalent disclaimer in Apache-2.0, sections 7 and 8).
The authors are not liable for any damage from its use, including data loss, corruption,
downtime or service disruption, in production or elsewhere. Test in a non-production environment
first, and verify every backup and restore yourself (restore it, compare document counts) before
you rely on it. See [Disclaimer](README.md#disclaimer).

### Changed

- Public README for operators (install from the Linux release archives and the published
  `ghcr.io` image first; the previous long reference is in [`docs/REFERENCE.md`](docs/REFERENCE.md)).
- crates.io package metadata: authors (Robert Goley and TenYears), keywords, categories, a
  docs.rs URL, an `include` list so the published crate stays under the crates.io size limit,
  and cargo-binstall hints. 1.5.1 is the first release published on crates.io
  (`cargo install searchdump-rs --locked`).

### Security

- `pin-project-lite` 0.2.19; 0.2.18 was yanked on 2026-12-02. No functional changes in searchdump.

## 1.5.0

Release date: 2026-11-30 (tag `v1.5.0`). Headline: multi reliability and operability. User-facing notes:
[`project/release/RELEASE-NOTES-1.5.0.md`](project/release/RELEASE-NOTES-1.5.0.md).

### Disclaimer

searchdump-rs is provided "as is", without warranty of any kind, as stated in the MIT license
(the same warranty disclaimer as the elasticdump-rs code it derives from; Node elasticdump,
whose behaviour it follows, has the equivalent disclaimer in Apache-2.0, sections 7 and 8).
The authors are not liable for any damage from its use, including data loss, corruption,
downtime or service disruption, in production or elsewhere. Test in a non-production environment
first, and verify every backup and restore yourself (restore it, compare document counts) before
you rely on it. See [Disclaimer](README.md#disclaimer).

### Added

- `searchdump-multi --retryChildren N` (N06; default 0, at most 10, opt-in): a child `searchdump` that exits 4
  (transient, rerun-safe) runs again up to N times, after 5s, 10s, 20s ... (at most 60s); each rerun has its own log
  (`LOGDIR/INDEX.STEP.retryN.log`) and `children.json` entry (`"retry": N`). With N > 0 the run exits 4 instead of 1
  when every failed item failed only on a child that still exited 4. Without the flag nothing changes.

- `--input-password-file FILE` (alias `--password-file`), `--output-password-file FILE`, `--input-password-stdin`
  (alias `--password-stdin`) and `--output-password-stdin` for `searchdump` (N13): the basic-auth password from a
  file or a pipe, out of `ps` and shell history, at the rank of `--input-password`/`--output-password`. One
  line (trailing CR/LF removed); one source per direction, one stdin flag, not with `--input=$`, and a terminal
  on stdin is refused (no prompt); each a usage error (exit 2). World-readable password files are warned about.
- Process hardening for `searchdump` and `searchdump-multi` (N13): `RLIMIT_CORE=0` and, on Linux,
  `PR_SET_DUMPABLE=0` at start-up (best effort, a warning on failure), through `rustix`'s safe API (the crate
  keeps `#![forbid(unsafe_code)]`). Password and `--httpAuthFile` buffers are zeroized once parsed (`zeroize`).
  Both crates were already in the dependency graph.

### Changed

- `searchdump-multi` handles SIGTERM and SIGHUP as it handles Ctrl-C (N01): no new step starts, every running
  child's process group gets SIGTERM, then SIGKILL after 5 seconds, the manifest and `LOGDIR/children.json` record
  the stopped steps, and it exits 128 + the signal (130 SIGINT, 143 SIGTERM, 129 SIGHUP). Before, SIGTERM or SIGHUP
  killed the parent at once and left its children running, and as PID 1 in a container it ignored SIGTERM
  (`docker stop` waited out its timeout, then SIGKILLed). Children are now signalled by process group (before,
  only the child itself), so what a child starts stops too. A second signal force-quits: the running children's
  process groups get SIGKILL and the parent exits at once, as `searchdump` does.

### Fixed

- `searchdump-multi`: a child's stats file with a huge `written` count overflowed the read count
  (`written + failed`, wrapping in release builds); it now saturates (N09 F-N09-1, found by fuzzing).

### Images

- Debian-based images (dhi-debian, public): the dpkg maintainer scripts that `apt-get upgrade` leaves for an upgraded
  libc (`libc-bin.postinst`, `libc6:<arch>.preinst/.postinst/.postrm`) are deleted like the openssl/passwd ones, so
  the image keeps its documented executable set (the security image check failed on main after a Debian libc
  update). The packages stay in the dpkg database for SBOMs and scanners.
- Base pins refreshed to the newest digests (security base_refresh run 46486465518): `dhi.io/debian-base`
  `c0157ccf…`, `dhi.io/static` `6bb8c68c…`, `dhi.io/alpine-base` `277e0dea…`; the public bases and the builders were
  already current.

### Testing

- N09: three cargo-fuzz targets for `searchdump-multi`'s untrusted inputs (`multi_manifest`,
  `multi_data_file_name`, `multi_child_stats`), which compile the binary's own format sources (now in
  `src/bin/searchdump-multi/formats.rs`, re-exported where they were; no behaviour change). The fuzz crate is
  edition 2024 and its lock is refreshed. A nightly `fuzz` job (nightly.yml, not ci.yml) runs every target for
  25 s with debug assertions on a cached corpus (`scripts/fuzz/seed.py --add`; `scripts/fuzz/smoke.sh`
  honours `FUZZ_DEBUG_ASSERTIONS=1`). Property tests: `page_docs` bounds and monotonicity (2), `page_bytes_shrink`
  (below the input, at least 1, fits the cap), `bulk_bytes` floors, cap and worker monotonicity, data-file names
  round trip in both namings, meta files never taken for data, `--retryChildren` back-off bounds.

- The `l4_003_page_bytes_caps_dump_pages` integration test waits until the index stats report the documents and a
  non-zero store size before dumping (it flaked on the secured OpenSearch CI profile).
- `searchdump-multi` runner unit tests: the fake child scripts are written by a short-lived `sh`, so a child forked
  by a parallel test can no longer hold a write fd to them and make the spawn fail with "Text file busy" (ETXTBSY;
  the N01/N06 tests doubled the concurrent spawns and the race showed up in the local gate).
- SUP-002 trace runner (`scripts/sup/trace.sh`, used by the nightly `trace` job and the release behaviour diff
  SUP-016): strace now runs as root (`sudo -n`) and starts the binary as the invoking user (`strace -u`). The N13
  `PR_SET_DUMPABLE=0` hardening stops an unprivileged tracer from reading syscall arguments, which turned every path
  and connect target into a raw pointer and failed the first v1.5.0 release-build; the binaries keep the hardening.

### Dependencies

- N14: full `cargo update` within semver (owner decision 2026-11-30 after the partial L5-006 refresh), e.g.
  `zstd` 0.14.5 / `zstd-safe` 8.4.0 / `zstd-sys` 2.2.0 (libzstd 1.6.0), `clap` 4.6.10, `hyper` 1.13, `bytes` 1.12.2,
  `flate2` 1.1.11, `zerocopy` 0.8.66, `icu_*` 2.4, `jiff` 0.2.46, `proptest` 1.12 (`rand` 0.10, test only); the fuzz
  crate's lock follows. Lock pins to keep one `jiff` and one `asyncband` (opendal-core 0.59.5 still uses jiff 0.2 /
  asyncband 0.7): `env_logger` 0.11.11, `reqsign-core` 3.3.2, `reqsign-aws-core` 3.2.0, `reqsign-aws-v4` 3.3.1,
  `reqsign-file-read-tokio` 3.0.7; lift them when opendal moves. Supply chain: 66 versions without an imported
  audit got `cargo vet` exemptions noted "1.5 (N14) ... not audited here" (55 replace the old version's exemption,
  11 new); the `deny.toml` zerocopy bypass moves to 0.8.66 (same `cargo.sh` and `ci/*.sh` maintainer scripts; the
  build script only runs `rustc --version`); geiger baseline 35120 -> 35237 used unsafe (crates with unsafe still
  138) and the build-time inventory re-baselined after reviewing the 8 changed build scripts and 3 proc-macros
  (docs/SUPPLY-CHAIN.md). `zstd_in`, `gzip_in` and `codec_decode` fuzzed against libzstd 1.6.0
  (120 s each with debug assertions) without findings.

- `cargo vet prune` after N14: 16 exemptions dropped, none added. 5 are for versions that left the graph
  (defmt, defmt-macros, defmt-parser, r-efi 5.3.0, rand_chacha 0.9.0); 11 are now covered by imported
  bytecode-alliance/mozilla audits (futures, futures-channel/-io/-macro/-sink 0.3.34, hex, num-traits,
  portable-atomic-util, rustc_version, unarray, want). `imports.lock` keeps only the audits in use (20 added
  for those 11, 90 unused entries removed). No audits written; `cargo vet --locked` passes.

- SUP-019 publisher snapshot refreshed (328 crates, 179 publishers; no owner changes): new utf_types (hsivonen) and
  core_detect (thomcc) from N14, plus the RustCrypto AEAD crates L4-004 brought in; quinn/defmt/wasip2 and others
  gone (docs/SUPPLY-CHAIN.md).

### Docs

- `docs/PARITY.md`: rows for `--pageBytes` (§3.2) and the `searchdump-multi` TLS flags (§3.5), both 1.4;
  "updated" date refreshed. `FEATURES-TODO.md`: 1.3-B marked done in 1.4.0; 1.3-A (`check-limits` subcommand)
  recorded as not done and still undecided (N15).

## 1.4.0

Release date: 2026-11-27 (tag `v1.4.0`). Headline: limits and multi polish. User-facing notes:
[`project/release/RELEASE-NOTES-1.4.0.md`](project/release/RELEASE-NOTES-1.4.0.md).

### Disclaimer

searchdump-rs is provided "as is", without warranty of any kind, as stated in the MIT license
(the same warranty disclaimer as the elasticdump-rs code it derives from; Node elasticdump,
whose behaviour it follows, has the equivalent disclaimer in Apache-2.0, sections 7 and 8).
The authors are not liable for any damage from its use, including data loss, corruption,
downtime or service disruption, in production or elsewhere. Test in a non-production environment
first, and verify every backup and restore yourself (restore it, compare document counts) before
you rely on it. See [Disclaimer](README.md#disclaimer).

### Security

- One HTTP client version: the cluster side moves from reqwest 0.12 to 0.13, the version OpenDAL's storage path
  already used, so reqwest 0.12, base64 0.22, quinn and h2 leave the dependency tree. reqwest is built with
  `rustls-no-provider`: searchdump always hands it its own rustls config (ring), so no aws-lc code is built.
- Encrypted PKCS#8 `--key` decryption moves to pkcs8 0.11 (RustCrypto 0.11 generation, shared with the S3
  signer), which removes the duplicate sha2/hmac/digest/const-oid/cpufeatures/block-buffer versions. The same key
  formats decrypt as before (PBES2 with PBKDF2-HMAC-SHA256 or scrypt and AES-128/256-CBC, as `openssl pkcs8
  -topk8 -v2 aes-256-cbc` writes); the SHA-1 PRF stays unsupported, as in 1.3.

### Added

- `searchdump-multi` TLS options (C11): `--ca`, `--cert`, `--key`, `--pass` (and searchdump's `--input-*` /
  `--output-*` names for the cluster's side) for the parent's own requests and every child; before, only
  `--insecure` was forwarded and private-CA users had to turn verification off. The key passphrase reaches the
  children only through their environment (`SEARCHDUMP_INPUT_TLS_PASS` / `SEARCHDUMP_OUTPUT_TLS_PASS`), never their
  command line. A flag for the other side, a certificate without a key, TLS flags with `--direction copy`, and a
  passphrase with a Node elasticdump child are refused.
- `searchdump`: the client-key passphrase from the environment: `SEARCHDUMP_TLS_PASS` (both directions),
  `SEARCHDUMP_INPUT_TLS_PASS`, `SEARCHDUMP_OUTPUT_TLS_PASS` (after `--pass` / `--{input,output}-pass`), masked in
  every log, debug line and error like the passwords.
- Per-child ids in `searchdump-multi` (C6): each child run gets a UUID (`SEARCHDUMP_CHILD_ID`) shown in the
  parent's new `child ID start:` / `child ID end:` lines and in failure messages, on every log line of the child
  (`[time LEVEL child ID]`), in its `--statsFile` (`child_id`, plus `target_index` with the restore target's index
  uuid noted mid-run and at the end), in the manifest (`children` per index) and in the new
  `LOGDIR/children.json` (id, index, step, log, pid, start, seconds, status, exit, target index).

- `--pageBytes=SIZE` (C9) for `searchdump` and `searchdump-multi`: caps each dump page by bytes. The first page
  is sized from the index's average stored document (with `--serverLimits auto`/`min` the smaller of it and the
  cluster's page budget, also with `off`); a page that still comes back bigger makes the later pages smaller in
  proportion (`--searchAfter`/PIT), or restarts a scroll whose first page was too big with a smaller page (its
  context cleared). Never raises `--limit`. multi sizes each index with it (manifest `sizing.reason` `page-bytes`)
  and passes it to searchdump data children; load and copy refuse it. Values below 1 MiB (down to `1kb`) are
  allowed but rarely practical (many more, smaller search requests).

- `searchdump-multi` honours `NODE_TLS_REJECT_UNAUTHORIZED=0` like searchdump and Node elasticdump (owner decision
  t255u): certificate verification is off for the parent's own requests, with searchdump's warnings
  (`NODE_TLS_REJECT_UNAUTHORIZED=0: TLS certificate verification is disabled`, `TLS certificate verification is
  DISABLED for URL`), and for every child (`--insecure`, plus the inherited variable). Before, the parent ignored
  it and failed on a private CA while its children would have accepted it. The parent now also prints the
  `DISABLED` warning for `--insecure`.

### Fixed

- A huge `--idleTimeout`, `--requestTimeout` or `--timeout` (for example `--idleTimeout 9223372036854775807`)
  is capped at about 100 years instead of panicking when the HTTP client adds it to the current time.

### Internal

- searchdump-multi split into modules (no behaviour change): `src/bin/searchdump-multi.rs` (5186 lines) is now
  `src/bin/searchdump-multi/` (`main.rs` plus `cli`, `tls`, `cluster`, `selection`, `types`, `files`, `manifest`,
  `discover`, `sizing`, `planner`, `flags`, `child/`, `ctx`, `dump`, `load`, `storage` and `run_local/`). Same
  binary name, options, help text (pinned by new golden tests), output and exit codes.

## 1.3.1

Release date: 2026-11-25 (tag `v1.3.1`). Security patch release; no behaviour changes in `searchdump` or
`searchdump-multi`. User-facing notes: [`project/release/RELEASE-NOTES-1.3.1.md`](project/release/RELEASE-NOTES-1.3.1.md).

### Disclaimer

searchdump-rs is provided "as is", without warranty of any kind, as stated in the MIT license
(the same warranty disclaimer as the elasticdump-rs code it derives from; Node elasticdump,
whose behaviour it follows, has the equivalent disclaimer in Apache-2.0, sections 7 and 8).
The authors are not liable for any damage from its use, including data loss, corruption,
downtime or service disruption, in production or elsewhere. Test in a non-production environment
first, and verify every backup and restore yourself (restore it, compare document counts) before
you rely on it. See [Disclaimer](README.md#disclaimer).

### Security

- `url` 2.5.9 (RUSTSEC-2026-0592, stack overflow in `Url::origin()` on nested `blob:` URLs; searchdump never calls
  it), with `form_urlencoded` 1.2.3, `rustls-webpki` 0.103.17 and `webpki-roots` 1.0.12; `base64` 0.23.1 (PR #2).
- Container images rebuilt on refreshed dhi.io base digests, resolved in CI (`security` `base_refresh` job):
  glibc 2.41-12+deb13u5 (CVE-2026-5435, CVE-2026-19499), krb5 1.21.3-5+deb13u2 (15 Kerberos ids) and zstd
  deb13u1 are fixed in the default `dhi-debian` image.
- The Debian images run `apt-get upgrade` before installing the OpenSSH client, which brings openssl
  3.5.9-1~deb13u1+dhi2 with DHI's backports for 8 OpenSSL ids (including the L-824 six). CVE-2026-84786 (DANE client
  NULL dereference, fixed upstream in 3.5.10) and five OpenSSL ids in the `-dhi-alpine` image (libssl3/libcrypto3
  3.5.9-r3) have no fixed package yet and are accepted with version-scoped scanner rules (see
  [SECURITY-CVE.md](SECURITY-CVE.md#openssl-359-l-831)). searchdump itself uses rustls; OpenSSL is in the images for
  the OpenSSH client behind `sftp://`, which stays in every image with a package manager.

### Changed

- CI: GitHub Actions bumped (checkout 7.0.1, upload-artifact 7.0.2, download-artifact 8.0.2, setup-zig 2.2.1,
  install-action 2.90.4; PR #8). New `security` dispatch option `base_refresh=true`: resolves the current dhi.io
  digests, probes the package repos, builds `dhi-debian` and `dhi-alpine` on them, runs an `sftp://` smoke test
  through each image's own `ssh` (`scripts/sup/image-sftp-smoke.sh`) and attaches grype/trivy reports.
- Supply chain: the SUP-019 publisher baseline is refreshed after review (bitflags, uuid, regex, regex-automata,
  regex-syntax and socket2 each lost owners under the Rust project's crate-ownership policy or an org move; no
  owner was added).

## 1.3.0

Release date: 2026-11-20 (tag `v1.3.0`). User-facing notes: [`project/release/RELEASE-NOTES-1.3.md`](project/release/RELEASE-NOTES-1.3.md).
The kvmsvr1 performance runs (Suite A/B/C and the 1.3-G retest) are run after tagging.
The November Suite A/B/C comparison (Node / 1.0.0 / 1.1.0 / 1.2.0) is in [`results/local/relcmp-20261117/`](results/local/relcmp-20261117/).
The later 1.4.0 / 1.5.0 kvmsvr1 comparison ([`results/local/relcmp-20261211/`](results/local/relcmp-20261211/), 2026-12-11/12) re-observed the 1.3-G OpenSearch 3 plain cases as normal.

### Disclaimer

searchdump-rs is provided "as is", without warranty of any kind, as stated in the MIT license
(the same warranty disclaimer as the elasticdump-rs code it derives from; Node elasticdump,
whose behaviour it follows, has the equivalent disclaimer in Apache-2.0, sections 7 and 8).
The authors are not liable for any damage from its use, including data loss, corruption,
downtime or service disruption, in production or elsewhere. It has been stable and fast in
our testing, but no test suite covers every cluster version, configuration, plugin and
storage backend. Test in a non-production environment first, and verify every backup and
restore yourself (restore it, compare document counts) before you rely on it. See
[Disclaimer](README.md#disclaimer).

### Changed

- **Minimum sizes for `--serverLimits=auto`/`min` and the HTTP 429 handling** (1.3 decision 3, 2026-11-17): sizing never
  uses less headroom than a quarter of the parent-breaker limit, pages / in-flight budgets and bulk requests are at
  least 1 MiB (bulks: unless the indexing-pressure budget split over the workers is smaller), a 429 split keeps later bulks at 1 MiB or more (1.2 could go down to 54-390 KB for the rest of a run on
  OpenSearch 3 small heaps), and a 429 page halving stops once at 10 documents. A smaller `--limit` / `--maxBulkBytes`
  you set still applies; `SEARCHDUMP_LIMITS_EXPERIMENT=nofloor` restores the 1.2 sizing.
- HTTP 429 split / halve warnings name the cause the server gave (for example the parent circuit breaker's "real
  usage" or indexing pressure), so a log shows why a request was made smaller (1.3 decision 4).
- `searchdump` (and so each `searchdump-multi` child log) writes one `bulk size summary` warning at the end of a load that met size 429s
  (429s, splits, resends, grows, lowest and final bulk size).
- Unchanged by decision (2, 2026-11-17): the 429 policy itself; `SEARCHDUMP_LIMITS_EXPERIMENT=retryfirst` and
  `growback` stay opt-in evaluations.

### Fixed

- `searchdump-multi`: a load could report an index as failed although every document was written, when the parent's
  final `POST /<index>/_refresh` (or a `_count`/GET/HEAD check) got a single HTTP 429 or 503 from a busy node (seen on
  OpenSearch 3 with a 256 MB heap). The parent now retries these read-only calls up to 6 times (250 ms to 4 s
  back-off). Affects 1.1.0 and 1.2.0 (1.3 decision 4).
- `--type alias` restore skips aliases of reserved system indices (`.security*`, `.async-search*`,
  `.fleet-secrets*`, `.opendistro_security`, `.plugins-security*`) with a warning. A host-only alias dump from a
  secured Elasticsearch 8/9 lists `.security-7` (alias `.security`), and the cluster refuses alias changes on it
  even for a superuser (HTTP 403), which failed the whole atomic `POST /_aliases` (also on `main`, CI-FIX-1).

## 1.2.0

Release date: 2026-11-16 (tag `v1.2.0`). User-facing notes, including what `--serverLimits` does and the
possible 1.3 changes: [`project/release/RELEASE-NOTES-1.2.md`](project/release/RELEASE-NOTES-1.2.md).

### Disclaimer

searchdump-rs is provided "as is", without warranty of any kind, as stated in the MIT license
(the same warranty disclaimer as the elasticdump-rs code it derives from; Node elasticdump,
whose behaviour it follows, has the equivalent disclaimer in Apache-2.0, sections 7 and 8).
The authors are not liable for any damage from its use, including data loss, corruption,
downtime or service disruption, in production or elsewhere. It has been stable and fast in
our testing, but no test suite covers every cluster version, configuration, plugin and
storage backend. Test in a non-production environment first, and verify every backup and
restore yourself (restore it, compare document counts) before you rely on it. See
[Disclaimer](README.md#disclaimer).

### Added

- **`--serverLimits=off|auto|min|check`** in `searchdump` and `searchdump-multi`: one read-only probe of the smallest
  data node's heap, breakers, indexing pressure and limits sizes pages, bulks and multi parallelism; `auto` and `min` only tighten.
  `check` prints the limits and exits 0 or 2 without moving data (it never validates the output path, so `--output=/dev/null` works).
- HTTP 429 handling by size: search pages halve and oversized bulks split mid-run.
- `searchdump-multi`: one probe and one `_stats` call in the parent; worker-first byte-budget scheduling; manifest `server_limits` and per-index sizing.
- Safe-simple examples (bash, docker/podman, kubernetes) with a `--serverLimits=check` preflight.

### Fixed

- `--serverLimits=check` with `--output=/dev/null` was refused as a usage error (L2-009 candidate, folded into L2-008).
- `safe-simple-dump` examples wrote an uncompressed file named `.json.gz`; they now pass `--fsCompress`.

## 1.1.0

Release date: 2026-11-16 (tag `v1.1.0`; release candidate verified on 2026-11-15). Roadmap: `FEATURES-TODO.md`, "Roadmap: 1.1 release"; order and checks:
`project/plan/ROADMAP-1.1-PLAN.md`. The user-facing notes, including the upgrade guide, are in
[`project/release/RELEASE-NOTES-1.1.md`](project/release/RELEASE-NOTES-1.1.md).

### Disclaimer

searchdump-rs is provided "as is", without warranty of any kind, as stated in the MIT license
(the same warranty disclaimer as the elasticdump-rs code it derives from; Node elasticdump,
whose behaviour it follows, has the equivalent disclaimer in Apache-2.0, sections 7 and 8).
The authors are not liable for any damage from its use, including data loss, corruption,
downtime or service disruption, in production or elsewhere. It has been stable and fast in
our testing, but no test suite covers every cluster version, configuration, plugin and
storage backend. Test in a non-production environment first, and verify every backup and
restore yourself (restore it, compare document counts) before you rely on it. See
[Disclaimer](README.md#disclaimer).

### Added

- **`--refreshInterval=<seconds>`** (default `5`). Refresh written indices at most this often
  while writing, plus once at the end of the run. Accepts seconds, optional decimals, and an
  optional trailing `s` (`0` to `86400`). `0` restores a refresh after every batch.
- **`--scrollDocSort`** (opt-in, default off). Adds `"sort":["_doc"]` to an unscored scroll
  body that has no user sort.
- **`--sliceCap=auto|min|total|false`** (default `auto`; `true` is an alias of `auto`) and
  **`--sliceField=<field>`**. `auto` caps a scroll dump's `--slices` to the smallest
  primary-shard count on Elasticsearch 7.10 only and keeps it as given on every other engine
  and undetectable versions (1.1-4a); `min` / `total` force the cap on any engine; `false`
  never caps. `--sliceField` slices on a numeric or date field with doc values.
- **`searchdump-multi --verifyCounts`**. Always re-read dumped or loaded data and fail the
  index when the child's reported record count differs.

- **`--restartOnContextLoss N`** (from the 1.0 line, L-804b). A scroll data dump from a cluster
  into a file restarts from the start, rewriting the file, up to N times when the scroll context
  is lost (default 0 = off). Refused with a usage error for PIT/search_after dumps, `--scrollId`,
  and outputs other than a file. The scroll-context-lost error suggests a point-in-time dump and
  this flag; when most failed writes are `cluster_block_exception`s, the exit-3 summary names the
  block (for a disk flood-stage block it suggests freeing disk and a higher `--retryAttempts`).
- **`sftp://` inside the container images** (from the 1.0 line, L-810i). Images built with a
  package manager install the OpenSSH client OpenDAL's SFTP backend runs (`openssh-client` on
  Debian-based images, `ssh-keysign` setuid bit removed; `openssh-client-default` on Alpine). The
  COPY-only `dhi-static` image is unchanged. The added Debian OpenSSH/Kerberos CVEs are accepted
  in SECURITY-CVE.md (owner, 2026-11-14). The user-admin and init-script tools its dependencies
  pull in (`useradd`/`usermod`/`chpasswd`/`vipw`, `service`, `update-rc.d`, `deb-systemd-*`, their
  dpkg maintainer scripts) are deleted from the Debian images (L-810j); the documented executable
  set is unchanged.

- **Examples updated for 1.1** (from the 1.0 line, L-810k). The `examples/` scripts rerun a step that
  exits 4 (`RERUNS`, `RERUN_DELAY`), the very-large-index dumps take an opt-in
  `RESTART_ON_CONTEXT_LOSS`, the copy scripts note that `--httpAuthFile` wins, the multi-index
  restores pass `--maxBulkBytes`, and 7 Kubernetes manifests with numeric `env` values (invalid) are
  fixed.
- **Low-memory test set** (L-818). `scripts/load/lowheap.py` runs `searchdump-multi` dump and load
  with the default flags against ES 7.10.2, 8.6.1, 8.19.23 and 9.1.2 at 256 MB and 384 MB heap;
  `--regression` shows the pre-1.1 flags failing.

### Changed

- **Safer `searchdump-multi` data defaults (1.1-10).** Data runs used `--limit=5000` and
  `--maxResponseMb=0`. On a small heap a single 5000-document scroll page took the cluster down:
  Elasticsearch 7.10.2 and 8.6.1 (bitnamilegacy, 256 MB heap) died with `OutOfMemoryError`
  (also at 384 MB with ~80 KB documents), and 8.19.23 answered HTTP 429 (parent breaker) until
  the retries ran out. Data runs now default to `--limit=1000` and keep searchdump's 256 MB
  response cap. A dump of an index whose documents average more than 16 KB stored uses
  proportionally fewer per page (about 16 MB stored per page, at least 1) and prints a note; an
  explicit `-- --limit=N` turns that off. With the new defaults all four engines (7.10.2, 8.6.1,
  8.19.23, 9.1.2) dump the same data at a 256 MB heap. Loads send at most 1000 documents and
  16 MB per bulk (`--maxBulkBytes=16mb`): 5000 PMC articles (~105 MB) were refused with HTTP 429
  even by a 1 GB heap (`indexing_pressure`), and 1000 of them by a 256 MB heap (parent breaker).
- **Refresh cadence (1.1-1).** The writer used to refresh the target after every bulk batch, as
  Node elasticdump does. It now refreshes the indices it wrote at most every 5 seconds (the
  clock starts at the first finished batch) and always once at the end of the run, including
  the `--concurrency 1` path, which before relied on the last batch's refresh.
  `--refreshInterval=0` restores the per-batch refresh (Node-identical request pattern);
  `--noRefresh` still sends no refresh and wins over `--refreshInterval`. After the run the
  same documents are visible; only readers watching *during* a restore see them up to the
  interval later. NODE-DIFFERENCES.md #26.

- **`_doc` sort for scroll dumps (1.1-3).** `--scrollDocSort` adds `"sort":["_doc"]` to a
  scroll body with no `sort` and a `match_all`/`match_none` query (or none). It is skipped,
  with an info log, for PIT, `--searchAfter`, `--scrollId`, `--searchWithTemplate`, a user
  sort, scoring queries and `track_scores`/`min_score`/`rescore`. The injected `sort` member
  is stripped from written hits; `"_score": null` remains. Default off: without the flag,
  requests and dump lines are unchanged. Node sets `sort: ['_doc']` on its request options
  object, not the body, so it never actually sends the sort and writes `"_score": 1`.
  NODE-DIFFERENCES.md #27.

- **Scroll slices capped to the shard count on Elasticsearch 7.10 (1.1-4, limited in 1.1-4a).**
  1.1-4a (owner decision 2026-11-14): the default `--sliceCap=auto` now caps only on
  Elasticsearch 7.10.x. The point-in-time perf run (`scripts/perf/results/pit-1.1.md`) showed the
  cap fixing ES 7.10 (`dump-scroll-s2` -63%, `s4` -34%) but slowing sliced scrolls on ES 8.19
  (`s4` +45%, `s8` +59%) and OpenSearch 3 (`s4` +62%, `s8` +101%), so every other engine keeps
  the pre-1.1-4 behaviour (`--slices` as given; `auto` reads the version with `GET /`). The
  version-aware basis below now applies only when the cap runs (ES 7.10, or a forced
  `--sliceCap=min|total`). Original 1.1-4 text: a sliced scroll with more slices than
  primary shards makes the engine filter every document of a shard per extra slice, which can
  be slower than an unsliced scroll. A scroll dump now reads `index.number_of_shards` of the
  input indices and lowers `--slices` to it with a warning (one shard: unsliced). The count is
  version-aware (`--sliceCap=auto`, default): Elasticsearch 7.11-9.4 assign slices across all
  shards of the request (elastic/elasticsearch#65706), so the total primary-shard count is the
  limit; Elasticsearch 5.0-7.10 and OpenSearch assign them per index, and Elasticsearch 9.5+
  scroll filters per shard again (elastic/elasticsearch#148664), so the smallest count is the
  limit there and when the version cannot be detected. The version (`GET /`) is only read when
  the input names several indices. `--sliceCap=min` / `total` force one count;
  `--sliceCap=false` keeps the requested number. `--sliceField` adds `"field"` to
  every slice (numeric/date field with doc values, checked with
  `GET /<index>/_mapping/field/<field>`; a missing, non-numeric or doc-values-less field is
  an error before the first search) and disables the cap. PIT is not capped. When the
  settings or mapping cannot be read, a warning is printed and the flags are used as given.
  Node has no slicing.

- **Compression runs on its own thread (1.1-9).** A compressed file output (`--fsCompress`,
  `--compressionType gzip|zstd`, split parts too) now feeds each part's encoder on a
  dedicated `searchdump-compress` thread, so gzip/zstd no longer stall the writer between
  batches. The compressed bytes are identical to 1.0. An encoder error surfaces on the next
  write, flush or seal; dropping a part (cancel, abort, error) stops its thread. The memory
  estimate counts 3 extra batches for compressed output. No flag.

- **Bulk encode/send overlap at `--concurrency 1` (1.1-6).** A batch is now validated and
  encoded while the previous one is in flight, then sent once that send has finished
  (written, retried or reported). Sends never overlap, so the requests and their order are
  unchanged; an error in batch N means batch N+1 is never sent. A run that ends with an
  error finishes the one batch in flight before exiting. `SEARCHDUMP_BULK_PIPELINE=0` turns
  it off (A/B switch, not a CLI flag). The version-conflict (409) and data-stream hints are
  now shared by all workers, so they are printed once per run also with `--concurrency N > 1`
  (they were printed once per batch there). The memory estimate counts 2 extra batches.

- **searchdump-multi runs its children asynchronously (1.1-8).** Child `searchdump` processes
  are awaited without holding a runtime thread per child. Ctrl-C now stops running children:
  SIGTERM first, SIGKILL after 5 s, and each stopped child is named with its log
  (`interrupted: stopped searchdump --type=data for INDEX (...)`); before, running children
  were left to finish. Exit status 130 is unchanged.

- **searchdump-multi uses the record counts its children report (1.1-7).** A data run of
  searchdump gets a hidden `--statsFile` and writes written/failed/overwritten/rejected
  counts when it succeeds. The dump summary and manifest `records` use that count; without
  it, the child's last `Total Writes: N` log line (searchdump and Node elasticdump formats);
  without both, the data files are read back as before. A load adds up each part's written +
  failed instead of reading every part before loading it. `--verifyCounts` always reads the
  files back and fails the index when the reported count differs. `--statsFile` is passed
  only when the child binary resolves to `searchdump*` (compatibility symlinks included; a
  Node `--elasticdumpBin` gets no unknown flag). `SEARCHDUMP_MULTI_DEBUG=1` prints the count
  source. Summary and manifest formats are unchanged.

- **Perf harness timer (1.1-5).** `scripts/load/measure.py` now blocks in `wait4` and samples
  `/proc` on a side thread, instead of polling `wait4` every 0.1 s. Wall times are no longer
  rounded up to the next ~0.1 s tick. Results carry `"timer": "blocking-wait4"`; 1.0.0-beta1
  numbers measured with the old harness are re-measured before any 1.1 comparison. Binaries
  are unchanged.

- **Exit status 4 for transient, rerun-safe failures** (from the 1.0 line, L-804b; behaviour
  change). A run that still fails after its retries because of the network, HTTP 429 or 5xx, or
  a lost scroll context now exits 4 instead of 1 when nothing was committed that a rerun would
  duplicate. A restore that already sent documents without `_id`, and every permanent failure,
  still exit 1; 0, 2, 3, 130 and 143 are unchanged. `searchdump-multi` keeps its own codes.
- **`--httpAuthFile` wins over every other credential source** (from the 1.0 line, L-645b;
  behaviour change). Its `user=`/`password=` pair is used for both directions even when the URL,
  `--input-*`/`--output-*`/`--username`/`--password` flags or `SEARCHDUMP_*` variables also give
  credentials; a warning names the sources it replaced, never their values.
- **Restore CPU and memory** (from the 1.0 line, L-808n to L-808r). memchr line splitting, one
  checked parse per document, the encoded batch moved (not copied) into the bulk request,
  pre-sized file batch buffers, and batches shared as `Bytes` through the sink. On 1.0 these cut
  100k-doc restore CPU by about half and peak RSS by about 17%; on 1.1 they were merged into the
  1.1-6 encode/send pipeline (not re-measured with the PIT batch).

### Fixed

- **No whole-cluster refresh (1.1-2).** A restore with no output index (documents keep their
  `_index`) used to send `POST /_refresh`, refreshing every index in the cluster after every
  batch. It now refreshes only the indices the run wrote (after `--prefix`/`--suffix`/rename),
  as `POST /a,b,…/_refresh?ignore_unavailable=true&allow_no_indices=true`, split so each URL
  stays under ~3 KB, and sends nothing when nothing was written. With an output index the
  request is unchanged. Node elasticdump refreshes the whole cluster after every batch in
  this case (`_data.js` `reindex()` posts `${base.url}/_refresh`); this is a deliberate
  difference. The data visible after the run is the same. NODE-DIFFERENCES.md #25.

- **Scroll dumps that pass the open scroll limit** (from the 1.0 line, L-809). "Too many scroll
  contexts" (`search.max_open_scroll_context`) is no longer retried: exit 1 at once, naming the
  setting, `--slices` and the point-in-time dump.
- **HTTP 413 names the limit** (from the 1.0 line, L-810). The empty-bodied 413 now says the
  request is larger than `http.max_content_length` and suggests a lower `--maxBulkBytes`.
- **Routed documents into a data stream are explained once** (from the 1.0 line, L-812). A data
  stream without `data_stream.allow_custom_routing: true` refuses documents that carry a routing
  value; the restore warns once per run (shared across `--concurrency` workers) instead of only
  listing item errors. Still exit 3.
- **The final HTTP 429 names the retry and load knobs** (from the 1.0 line, L-804a).
- **searchdump-multi names a stopped child cleanly.** After Ctrl-C, an index loaded from a single
  data file was reported as `FAILED  IX: : interrupted: ...` (an empty context between the
  colons); the part is named only when the index has several.
- **A lost scroll context names the point-in-time way out** (from the 1.0 line, L-804c): the
  context-lost error suggests `--searchAfter --pit` and `--restartOnContextLoss N`; exit 4.

### Upgrade notes

- **`searchdump-multi` page size.** Data runs now use 1000 documents per page (fewer for large
  documents) and the default 256 MB response cap. To get the 1.0 behaviour, pass
  `-- --limit=5000 --maxResponseMb=0`. Loads split bulks at 16 MB (`-- --maxBulkBytes=100mb` for the
  1.0 size).
- **Exit status 4.** Scripts that test for exactly 1 should also accept 4 (transient, safe to
  rerun). Scripts that treat any non-zero status as failure are unaffected.
- **`--httpAuthFile`.** If you pass an auth file together with URL or flag credentials, the file
  now wins.
- **Refresh default.** Scripts that need documents to become searchable after every batch
  should pass `--refreshInterval=0`. `--noRefresh` is unchanged and wins over
  `--refreshInterval`.
- **Scroll `--slices`.** On Elasticsearch 7.10 a value higher than the primary-shard count is
  now lowered, with a warning (the smallest count of the input indices); other engines keep it
  as given (1.1-4a; see README "Tuning"). Pass `--sliceCap=false` to keep the requested number, or
  `--sliceCap=min|total` to choose the count. PIT is not capped.
- **Dump lines.** Unchanged unless `--scrollDocSort` is set (then `"_score": null`, and the
  returned `sort` member is not written). Leave the flag off to stay identical to 1.0 and
  Node.
- **searchdump-multi Ctrl-C.** Running children are now stopped (SIGTERM, then SIGKILL after
  5 s). Previously they were left to finish.
- **searchdump-multi counts.** Manifest and summary formats are unchanged. Pass
  `--verifyCounts` to keep the old always-rescan check and fail the index on a mismatch.
- **Compatibility.** Dump files, `multielasticdump.json`, `SEARCHDUMP_*` / `ELASTICDUMP_*`
  names, and the `elasticdump` / `elasticdump-rs` / `multielasticdump` symlinks are
  unchanged. These changes are for 1.1 only; they are not backported to 1.0.

### Performance

Point-in-time results for each 1.1 commit (es710, es819, os3; plain) finished 2026-11-14: see
[`project/release/RELEASE-NOTES-1.1.md`](project/release/RELEASE-NOTES-1.1.md#performance) and the full tables in
[`scripts/perf/results/pit-1.1.md`](scripts/perf/results/pit-1.1.md) (grokbox) and
[`scripts/perf/results/v1.1-pit-kvmsvr1.md`](scripts/perf/results/v1.1-pit-kvmsvr1.md) (kvmsvr1, 27/27 pass,
beta1 on every engine, Node median 2.41× / 1.97× / 1.99×). Short version: the 5 s refresh
cadence (1.1-1) cut restore wall time by roughly 20-40%; the slice cap (1.1-4) fixes the es710 over-sliced
scroll dumps (-34..-63%) but slowed already-fast scroll slices on ES 8.19 / OpenSearch 3, so 1.1-4a limits the
default cap to ES 7.10 (not re-measured with the full batch); the other items are within noise.

## 1.0.0

First stable release. The program source is identical to 1.0.0-beta1 (only the version number changes). This tag adds
documentation, the `examples/` tree, the release-eval performance harness, and the
completed performance-suite results.

### Disclaimer

searchdump-rs is provided "as is", without warranty of any kind, as stated in the MIT license
(and the Apache-2.0 license of the code it is modelled on). The authors are not liable for any
damage from its use, including data loss, corruption, downtime or service disruption, in
production or elsewhere. It has been stable and fast in our testing, but no test suite covers
every cluster version, configuration, plugin and storage backend. Test in a non-production
environment first, and verify every backup and restore yourself (restore it, compare document
counts) before you rely on it. See
[Disclaimer](README.md#disclaimer).

### Added

- **Examples.** The whole `examples/` tree ships in the repository and in every release archive:
  bash, Docker/Podman, and Kubernetes dump and restore starters for minimum resources, fastest
  dump, very large indexes, secure TLS and auth, object storage, cluster-to-cluster copy, and
  multi-index runs, plus the `.ini.example` templates and READMEs.
- **Release-eval harness.** `scripts/perf/release-eval.sh` (and the rest of `scripts/perf`,
  including `run-suite.sh`, `suite.py`, `aggregate.py`, `selftest.py`, `RELEASE-EVAL.md`, and
  the recorded baselines and v1.0.0-beta1 results) ships in every release archive so a Linux
  host can time a published build against the usual engine set and, optionally, Node
  elasticdump, then commit results back. See [`scripts/perf/RELEASE-EVAL.md`](scripts/perf/RELEASE-EVAL.md).
  A live run also needs `scripts/it` from a repo checkout (engine images, `up.sh` / `down.sh`).
- Performance-suite results for this code (measured on v1.0.0-beta1, whose binaries match this
  release): 576 passed, 0 failed, 16 skipped; searchdump was a median 2.01× faster than Node
  elasticdump and was never slower. See
  [`scripts/perf/results/v1.0.0-beta1-L0.md`](scripts/perf/results/v1.0.0-beta1-L0.md).

### Changed

- Version is 1.0.0. No `src/` changes relative to 1.0.0-beta1. `Cargo.toml`, `Cargo.lock` and
  the Dockerfile `VERSION` label are bumped to 1.0.0. The release archives now also include
  `examples/` and `scripts/perf`.

### Known issues

- `sftp://` URLs do not work inside the container images. OpenDAL's SFTP backend runs the system OpenSSH `ssh`
  client, which the images do not include (Dropbear's client is not compatible). SFTP works with the host binaries
  and release archives on systems with OpenSSH installed. S3, B2 and `fs://` are not affected.
- Backblaze B2 (`b2://`) is compile-tested only. It has not been run against a real B2 account (pending owner
  credentials; see TESTING-TODO.md).

### Upgrade notes

- From 1.0.0-beta1: no binary or flag changes. Point image and archive tags at `1.0.0` instead of
  `1.0.0-beta1`. The `examples/` and `scripts/perf` trees are new in the archives.
- From earlier names (`elasticdump-rs` / `multielasticdump`): see the 1.0.0-beta1 upgrade notes below.

## 1.0.0-beta1

First tagged release under the new name, as a beta. Version 1.0.0 will follow after a full
regression run.

### Disclaimer

searchdump-rs is provided "as is", without warranty of any kind, as stated in the MIT license
(and the Apache-2.0 license of the code it is modelled on). The authors are not liable for any
damage from its use, including data loss, corruption, downtime or service disruption, in
production or elsewhere. It has been stable and fast in our testing, but no test suite covers
every cluster version, configuration, plugin and storage backend, and a beta release in particular
may still contain bugs. Test in a non-production environment first, and verify every backup and
restore yourself (restore it, compare document counts) before you rely on it. See
[Disclaimer](README.md#disclaimer).

### Changed

- **Renamed** from elasticdump-rs-fork to searchdump-rs (repository
  github.com/robertgoley/searchdump-rs). The binaries are now `searchdump` (was `elasticdump-rs`)
  and `searchdump-multi` (was `multielasticdump`); the library crate is `searchdump_rs`.
- Environment variables are now `SEARCHDUMP_*`. The old `ELASTICDUMP_*` names still work as
  deprecated aliases and print a one-time warning; when both are set, the new name wins.
- Minimum Rust version is 1.91 (`rust-toolchain.toml` pins 1.91.1).
- The default container image is the dhi.io Debian 13 image with a shell (`dhi-debian`, linux/amd64).
  The shell-less `dhi.io/static` image, the previous default, is still built as `dhi-static`.
- README rewritten: origin and credits (elasticdump-rs by TenYears, Node elasticdump), install,
  usage, compatibility notes, performance figures from recorded runs only, trademarks.

### Added

- **Object storage and SFTP** through OpenDAL 0.59: `s3://`, `b2://`, `sftp://` and `fs://` as
  `--input`/`--output` for `searchdump` and `searchdump-multi` (copy and staged dump/load),
  settings in `--inputStorageConfig`/`--outputStorageConfig` files or environment variables (no
  secrets in URLs). Tested against MinIO and RustFS (including SSE-C), OpenSSH and Dropbear SFTP,
  and the local filesystem; Backblaze B2 and AWS S3 are compile-tested only so far.
- `searchdump-multi` (formerly `multielasticdump`) ships in the release archives next to
  `searchdump`.
- Compatibility names in every container image and release archive: `elasticdump` and
  `elasticdump-rs` -> `searchdump`, `multielasticdump` -> `searchdump-multi`.
- Release workflow: archives for x86_64/aarch64 glibc and musl, SHA-256 checksums, a CycloneDX
  SBOM, GitHub build-provenance attestations, container images on ghcr.io, and a draft GitHub
  release for review.

### Known issues

- `sftp://` URLs do not work inside the container images. OpenDAL's SFTP backend runs the system OpenSSH `ssh`
  client, which the images do not include (Dropbear's client is not compatible). SFTP works with the host binaries
  and release archives on systems with OpenSSH installed. S3, B2 and `fs://` are not affected.
- Backblaze B2 (`b2://`) is compile-tested only. It has not been run against a real B2 account (pending owner
  credentials; see TESTING-TODO.md).
- The full performance-suite numbers for this tag were still being collected at release time. Earlier recorded
  runs are in [README Performance](README.md#performance); the v1.0.0-beta1 suite results will be added when that
  run finishes.

### Upgrade notes

- **Binaries.** `elasticdump-rs` is now `searchdump`, and `multielasticdump` is now `searchdump-multi`. Every
  container image and release archive also ships compatibility names: `elasticdump` and `elasticdump-rs` →
  `searchdump`, `multielasticdump` → `searchdump-multi`.
- **Environment variables.** The new names are `SEARCHDUMP_*`. The old `ELASTICDUMP_*` names still work as
  deprecated aliases and print a one-time warning; when both are set, the new name wins.
- **Manifest.** `searchdump-multi` still writes and reads the manifest file as `multielasticdump.json` (unchanged,
  so existing dump directories keep working).

### Security

- opendal 0.59.5 removes the dependency advisories RUSTSEC-2026-0194, RUSTSEC-2026-0195 and
  RUSTSEC-2026-0385; `deny.toml` and the cargo-audit configuration no longer ignore any advisory.

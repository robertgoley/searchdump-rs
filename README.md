# searchdump-rs

[![CI](https://github.com/robertgoley/searchdump-rs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/robertgoley/searchdump-rs/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/searchdump-rs.svg)](https://crates.io/crates/searchdump-rs)
[![License: MIT](https://img.shields.io/github/license/robertgoley/searchdump-rs)](LICENSE)
[![Release](https://img.shields.io/github/v/release/robertgoley/searchdump-rs)](https://github.com/robertgoley/searchdump-rs/releases/latest)

searchdump-rs is a Rust command-line tool for backing up, restoring and copying
**Elasticsearch and OpenSearch** data, mappings, settings, templates, policies and
related cluster state — between clusters, files, object storage and SFTP. It is
aimed at operators who already use (or would use) Node
[elasticdump](https://github.com/elasticsearch-dump/elasticsearch-dump): the flags
and dump formats are compatible, so existing scripts and files keep working, and
on recorded comparisons it runs **1.30× to 6.69× faster** than elasticdump 6.125.1
(see [Performance](#performance)).

Two binaries ship in every release:

- **`searchdump`** — one index or one item type per run (the counterpart of Node `elasticdump`)
- **`searchdump-multi`** — many indices at once, in parallel, to or from a dump directory (the counterpart of Node `multielasticdump`), plus whole-directory copies between stores

The latest release is **[v1.5.2](https://github.com/robertgoley/searchdump-rs/releases/tag/v1.5.2)** (2026-12-12).
Release binaries are **Linux only** (x86_64 and aarch64). Worked scripts and Kubernetes
Jobs are in [`examples/`](examples/). The full flag, type, storage and operations
reference is in [`docs/REFERENCE.md`](docs/REFERENCE.md).

## Disclaimer

searchdump-rs is provided **as is, without warranty of any kind**, as set out in its
[MIT license](LICENSE) (the same warranty disclaimer as the elasticdump-rs code it
derives from; Node elasticdump, whose behaviour it follows, has the equivalent
disclaimer in Apache-2.0, sections 7 and 8). The authors accept no liability for any
damage from its use, including data loss, data corruption, downtime or service
disruption, in production or anywhere else.

It has been stable and fast in our testing (see [`TESTING-MATRIX.md`](docs/internal/TESTING-MATRIX.md)),
but no test suite can cover every cluster version, plugin and storage backend. Before
you rely on it:

- try it in a non-production environment first;
- verify every backup independently: restore it somewhere, then compare document
  counts (and spot-check documents, mappings and settings) against the source;
- keep your existing backup method until those checks pass for your own data.

## Install and build

### Linux release archives

Download a `.tar.gz` from the
[v1.5.2 release](https://github.com/robertgoley/searchdump-rs/releases/tag/v1.5.2)
(or the [latest release](https://github.com/robertgoley/searchdump-rs/releases/latest)).
Each archive unpacks to a directory of the same name, containing `searchdump`,
`searchdump-multi`, compatibility symlinks (`elasticdump`, `elasticdump-rs`,
`multielasticdump`), `LICENSE`, `THIRD-PARTY-NOTICES.md`, `README.md`,
`CHANGELOG.md`, `examples/` and `scripts/perf`.

Preferred builds are the glibc ones (`*-linux-gnu`, glibc 2.28 or newer, mimalloc).
The `*-linux-musl` builds are statically linked and use musl's allocator. There are
no macOS or Windows archives.

| Asset | Platform |
|---|---|
| [`searchdump-rs-1.5.2-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/robertgoley/searchdump-rs/releases/download/v1.5.2/searchdump-rs-1.5.2-x86_64-unknown-linux-gnu.tar.gz) | Linux x86_64, glibc 2.28+ |
| [`searchdump-rs-1.5.2-aarch64-unknown-linux-gnu.tar.gz`](https://github.com/robertgoley/searchdump-rs/releases/download/v1.5.2/searchdump-rs-1.5.2-aarch64-unknown-linux-gnu.tar.gz) | Linux aarch64, glibc 2.28+ |
| [`searchdump-rs-1.5.2-x86_64-unknown-linux-musl.tar.gz`](https://github.com/robertgoley/searchdump-rs/releases/download/v1.5.2/searchdump-rs-1.5.2-x86_64-unknown-linux-musl.tar.gz) | Linux x86_64, static musl |
| [`searchdump-rs-1.5.2-aarch64-unknown-linux-musl.tar.gz`](https://github.com/robertgoley/searchdump-rs/releases/download/v1.5.2/searchdump-rs-1.5.2-aarch64-unknown-linux-musl.tar.gz) | Linux aarch64, static musl |

Checksums: a `.sha256` file next to each archive, and a combined
[`SHA256SUMS`](https://github.com/robertgoley/searchdump-rs/releases/download/v1.5.2/SHA256SUMS).
Every archive has a GitHub build-provenance attestation:

```bash
VER=1.5.2
ARCH=x86_64-unknown-linux-gnu   # or aarch64-unknown-linux-gnu, or the musl targets
curl -fsSL -O "https://github.com/robertgoley/searchdump-rs/releases/download/v${VER}/searchdump-rs-${VER}-${ARCH}.tar.gz"
curl -fsSL -O "https://github.com/robertgoley/searchdump-rs/releases/download/v${VER}/searchdump-rs-${VER}-${ARCH}.tar.gz.sha256"
sha256sum -c "searchdump-rs-${VER}-${ARCH}.tar.gz.sha256"
tar xzf "searchdump-rs-${VER}-${ARCH}.tar.gz"
# optional: install onto PATH
sudo install -m 0755 "searchdump-rs-${VER}-${ARCH}/searchdump" "searchdump-rs-${VER}-${ARCH}/searchdump-multi" /usr/local/bin/
# optional: verify the build attestation
gh attestation verify "searchdump-rs-${VER}-${ARCH}.tar.gz" --repo robertgoley/searchdump-rs
```

The same URL pattern applies to later releases: `…/releases/download/v<version>/searchdump-rs-<version>-<target>.tar.gz`.

### crates.io

```bash
cargo install searchdump-rs --locked
# or, to skip compiling and use the GitHub release binary:
cargo binstall searchdump-rs
```

`cargo install` compiles from source (Rust 1.99 or newer; a release build needs a few GB of RAM).
`cargo binstall` downloads the Linux release archive for your architecture. Building from a git
checkout is described below.

### Container image

Published images need no extra registry login:

```bash
docker pull ghcr.io/robertgoley/searchdump-rs:1.5.2
# or: podman pull ghcr.io/robertgoley/searchdump-rs:1.5.2
docker run --rm ghcr.io/robertgoley/searchdump-rs:1.5.2 --help
docker run --rm -v "$PWD:/data" ghcr.io/robertgoley/searchdump-rs:1.5.2 \
  --input=https://es:9200/logs --output=/data/logs.data.json
```

`:1.5.2` and `:latest` are the default image (linux/amd64). The image entrypoint is
`searchdump`; `searchdump-multi` is next to it. Compatibility names `elasticdump`,
`elasticdump-rs` and `multielasticdump` are also on `PATH` (for example
`docker run --rm --entrypoint searchdump-multi ghcr.io/robertgoley/searchdump-rs:1.5.2 …`).

Other published tags of the same release, all under `ghcr.io/robertgoley/searchdump-rs`:

| Tag | Notes |
|---|---|
| `1.5.2`, `latest`, `1.5.2-dhi-debian` | Default. Debian-based, glibc + mimalloc, includes a shell |
| `1.5.2-public` | Debian public bases, glibc + mimalloc, includes a shell |
| `1.5.2-alpine` | Alpine public bases, musl, includes a shell |
| `1.5.2-dhi-static` | Smallest; no shell (from 1.6.0 `sftp://` works here too, via the built-in SSH client) |
| `1.5.2-dhi-alpine` | Alpine-based, musl, includes a shell |

Pulling these tags from GHCR does **not** require a dhi.io account. Building the
default image types from this repository does; see
[Container image](docs/REFERENCE.md#container-image) in the reference (or use the
`public` / `alpine` Make targets, which use Docker Hub bases only). How releases
are cut, attested and tagged is in the
[Releases](docs/REFERENCE.md#releases) section of the reference.

### Build from source

Rust 1.99 or newer is required (`rust-toolchain.toml` pins 1.100.1, the CI toolchain).
A `--release` build uses fat LTO and needs a few GB of RAM.

```bash
git clone https://github.com/robertgoley/searchdump-rs.git && cd searchdump-rs
cargo build --release
# binaries: target/release/searchdump and target/release/searchdump-multi
cargo build --profile it    # lighter optimised build (no LTO), used by the test harness
```

Default features include object storage (`opendal`) and SFTP (`opendal-sftp`; since 1.6.0
`sftp://` uses a built-in SSH client, so no `ssh` binary is needed at run time). glibc Linux builds use
mimalloc as the global allocator; musl builds use musl's allocator. Details and
allocator feature flags are in [`docs/REFERENCE.md`](docs/REFERENCE.md#install-and-build).

## Quick start

Credentials for a cluster can come from `SEARCHDUMP_INPUT_USERNAME` /
`SEARCHDUMP_INPUT_PASSWORD`, the matching `SEARCHDUMP_OUTPUT_*` variables, or
`--httpAuthFile`. `--serverLimits=auto` (the default since 1.2) reads the cluster's
limits and sizes pages and bulks from them; `--serverLimits=check` prints the plan
and exits.

**Backup and restore one index** (order matters: settings create the index, then
mapping, then data):

```bash
for t in settings mapping data; do
  searchdump --input=https://es:9200/logs --output=logs.$t.json --type=$t
done
for t in settings mapping data; do
  searchdump --input=logs.$t.json --output=https://es:9200/logs --type=$t
done
```

**Copy one index** between clusters:

```bash
searchdump --input=https://src:9200/logs --output=https://dst:9200/logs \
  --limit=5000 --concurrency=4
```

**Gzip-compressed dump**, split into parts:

```bash
searchdump --input=https://es:9200/logs --output=logs.data.json \
  --fileSize=500mb --fsCompress
```

**Many indices at once** with `searchdump-multi` (default `--direction=dump`):

```bash
searchdump-multi --input=https://es:9200 --output=/backup --match='^logs-'
searchdump-multi --direction=load --input=/backup --output=https://es2:9200
```

**Dump to S3** (credentials and endpoint in an INI file; `chmod 600`):

```bash
searchdump --input=https://es:9200/logs --output=s3://backups/logs.data.json \
  --outputStorageConfig=s3.ini
```

`searchdump --help` and `searchdump-multi --help` list every flag. Ready-made
scripts, including a “safe simple” path that checks limits first, are in
[examples/](examples/README.md#safe-simple-recommended). More patterns (sliced PIT
dumps, zstd, directory-to-directory copy, index renaming, ILM → ISM) are in the
[reference](docs/REFERENCE.md#quick-usage).

## Compatibility

Tested against the following engines, each in a plain and a secured (basic auth +
TLS) profile, including cluster-to-cluster copies across engines. Minimum supported
versions are Elasticsearch 7.x and OpenSearch 1.x. See
[`TESTING-MATRIX.md`](docs/internal/TESTING-MATRIX.md) for the exact images and coverage.

| Engine | Versions tested |
|---|---|
| Elasticsearch | 7.10.2 (OSS and default distributions), 7.17.29, 8.6.1, 8.19.23, 9.1.2 |
| OpenSearch | 1.3.20, 2.19.7, 3.9.0 |

Checked against Node elasticdump **6.125.1** for CLI and file-format interop
(including digest-equal data dumps).

- Same flag names and spellings, same NDJSON data format and metadata file formats;
  dumps made by either tool load with the other.
- `searchdump-multi --nodeCompat` writes the layout Node's `multielasticdump` loads;
  `searchdump-multi --direction=load` reads Node-made dump directories.
- The `searchdump-multi` manifest file is still named `multielasticdump.json`, so
  existing dump directories load and `--resume` as before.
- Environment variables were renamed from `ELASTICDUMP_*` to `SEARCHDUMP_*`; the
  old names still work (deprecated, with a warning).
- **Not supported** (clear error, or a warning that the flag does nothing):
  JavaScript `--transform` and other JS hooks, AWS SigV4 signing, OpenSearch
  Serverless, CSV, SOCKS5, `--delete`. Node's `--s3*` flags warn and do nothing;
  use `s3://` URLs instead. See [`FEATURES-TODO.md`](docs/internal/FEATURES-TODO.md).
- Deliberate differences (safer defaults, stricter errors, integers above 2^53
  kept, gzip and zstd, sliced retrieval) are listed in
  [`NODE-DIFFERENCES.md`](NODE-DIFFERENCES.md) and in the
  [reference](docs/REFERENCE.md#intentional-differences-from-node-elasticdump).

## Object storage and SFTP (OpenDAL)

`--input` and `--output` accept `s3://`, `b2://`, `sftp://` and `fs://` URLs in
addition to cluster URLs, file paths and `$` (stdout/stdin). Pass settings and
credentials with `--inputStorageConfig` / `--outputStorageConfig` (INI files).
Since 1.6.0 `sftp://` uses a built-in, pure-Rust SSH client, so no OpenSSH `ssh` client is
needed on the host or in the container images (all image types, `dhi-static` included,
support it; the images no longer install `openssh-client`). It does not read `~/.ssh/config`
(`ProxyJump`) or use SSH certificates; see the reference. Full examples and INI
keys: [Object storage and SFTP](docs/REFERENCE.md#object-storage-and-sftp-opendal).

## Performance

On recorded runs committed in this repository, searchdump was **1.30× to 6.69×
faster** than Node elasticdump 6.125.1 (wall-clock), depending on the scenario.
“× faster” is Node wall time divided by searchdump wall time.

The largest of those speed-ups is a gzip dump of 1 million documents on
Elasticsearch 7.17 (**6.69×**); copy on that same single-node setup was **1.30×**
(engine-bound: searchdump used about half a core). On OpenSearch 2.19.7 at 100k
documents, a gzip dump was **5.4×**. Figures are medians of 3 runs; dumps were
digest-equal to Node's output. Absolute times depend on the cluster, network and
disk.

A later 16-engine kvmsvr1 comparison of 1.4.0 and 1.5.0 with Node elasticdump 6.125.1
(2026-12-11/12, [results/local/relcmp-20261211](results/local/relcmp-20261211/)) found 1.5.0 a
median **1.92×** faster than Node across the Suite A cases, PIT `--slices 16` about **15.4×**
faster than unsliced Node on a 2M-document index (Suite C), and 56/56 low-memory operations
passed (Suite B).

| Scenario | Engine | Node s | searchdump s | × faster | Source |
|---|---|---|---|---|---|
| dump, defaults (`--limit 100`) | ES 7.17, 1M docs | 25.04 | 15.38 | 1.63× | [L-808](results/local/L-808.md) |
| dump `--limit 5000 --fsCompress` | ES 7.17, 1M docs | 42.63 | 6.37 | 6.69× | [L-808](results/local/L-808.md) |
| dump, PIT `--slices 8` (Node unsliced) | ES 7.17, 1M docs | 13.59 | 2.11 | 6.44× | [L-808](results/local/L-808.md) |
| restore `--limit 5000 --concurrency 4 --noRefresh` | ES 7.17, 1M docs | 33.22 | 17.66 | 1.88× | [L-808](results/local/L-808.md) |
| copy, same flags | ES 7.17, 1M docs | 23.00 | 17.64 | 1.30× | [L-808](results/local/L-808.md) |
| dump `--limit 5000 --fsCompress` | OS 2.19.7, 100k docs | 3.32 | 0.62 | 5.4× | [L-808 bench](docs/bench/l808-opensearch-2.19.7-100k.json) |

Defaults match Node (`--limit 100`, concurrency 1). For throughput, a typical
starting point is `--limit 5000 --concurrency 4`. For scroll dumps, add `--slices`
equal to the primary-shard count; PIT (`--searchAfter --pit`) tolerates more slices
than shards.

Full tables (including CPU-s, RSS, compression-level tradeoffs and `--serverLimits`
tuning) are in the [Performance](docs/REFERENCE.md#performance) reference.

## Credits

This repository started as a fork of
[elasticdump-rs](https://github.com/tenyears-tech/elasticdump-rs) by TenYears
(Copyright (c) 2025 TenYears, MIT License). Its retrieval and staged-output code
is still here, and its license and copyright notice are kept in [`LICENSE`](LICENSE).
Most of the current code (additional types, restore, cross-engine handling,
`searchdump-multi`, storage backends, and the test and supply-chain tooling) was
written in this fork. The project was named elasticdump-rs-fork until 2026-11-11.

It is a spiritual and compatibility derivative of Node
[elasticdump](https://github.com/elasticsearch-dump/elasticsearch-dump)
(elasticsearch-dump, Apache-2.0). No Node code is included; its behaviour and
defaults were studied from its source so that the CLI flags and file formats stay
compatible. Twelve test fixtures are reused unchanged under Apache-2.0
([`tests/fixtures/node`](tests/fixtures/node/SOURCE.md)).

Development of this project has been **AI-assisted**: it is an AI-powered rewrite
and extension of that earlier elasticdump-rs work, as also noted in the GitHub
repository description. Please evaluate the code, tests and results yourself.

## License

MIT, see [`LICENSE`](LICENSE). Third-party material (the reused test fixtures, the
bundled mimalloc and jemalloc C code, and the Rust crates) and its licenses are
listed in [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md).

## Contributing

Bug reports and pull requests are welcome in this repository. There is no separate
contributing guide yet. Please include the searchdump version (`searchdump --version`),
the Elasticsearch or OpenSearch version, and a command line that reproduces the
problem (redact credentials). The integration-test and load-harness layout is
described in [`docs/REFERENCE.md`](docs/REFERENCE.md#testing) and
[`TESTING-MATRIX.md`](docs/internal/TESTING-MATRIX.md).

## Security

Please report vulnerabilities privately through
[GitHub Security Advisories](https://github.com/robertgoley/searchdump-rs/security/advisories/new)
rather than a public issue, when the report is about a security defect in
searchdump itself. Credential handling and related notes are in the
[reference](docs/REFERENCE.md#security-notes). The inventory of known issues in
dependency and image scans is [`SECURITY-CVE.md`](SECURITY-CVE.md).

## Further documentation

- [`docs/REFERENCE.md`](docs/REFERENCE.md) — flags, types, `searchdump-multi`, storage, reliability, memory, container builds, releases, testing
- [`CHANGELOG.md`](CHANGELOG.md) — release history
- [`examples/`](examples/) — Kubernetes, Docker/Podman and bash recipes
- [`docs/SUPPLY-CHAIN.md`](docs/SUPPLY-CHAIN.md) — how releases are built and verified

## Trademarks

Elasticsearch is a trademark of Elasticsearch B.V., registered in the U.S. and in
other countries. OpenSearch is a trademark of LF Projects, LLC. searchdump-rs is an
independent project and is not affiliated with, endorsed by or sponsored by
Elasticsearch B.V., LF Projects, LLC, or the elasticsearch-dump project.

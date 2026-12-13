# Handoff: 1.4.0 and 1.5.0 performance runs on kvmsvr1

Self-contained pickup document for a local agent on **kvmsvr1**. No prior context is required.
Written 2026-12-04 (America/New_York) from `main` at `933cc9a`, and revised the same evening
(t123u) so the campaign is **only v1.4.0 and v1.5.0**.
Owner: Robert Goley. Repo: https://github.com/robertgoley/searchdump-rs.

**Status: done.** The campaign ran on kvmsvr1 on 2026-12-11/12 and its results were committed to `main`
as [`results/local/relcmp-20261211/`](../../results/local/relcmp-20261211/) in `7b674b6`
(`L5-030: 1.4.0 and 1.5.0 kvmsvr1 Suite A/B/C results (1.5 vs 1.4, each vs Node)`, 2026-12-13).
This document is kept as the record of the protocol.

Robert (2026-12-04, t122u / t123u): the 1.4 and 1.5 releases did not get a full performance
test on kvmsvr1. Write the handoff for just those two releases, in the same style as earlier
kvmsvr1 runs.

---

## 1. Goal

On **kvmsvr1**, measure published **v1.4.0** and **v1.5.0** with the same three-suite protocol
used for Node / 1.0.0 / 1.1.0 / 1.2.0 in November 2026:

- **Suite A** — regular L0 speed suite, 16 engines, 3 measured reps after 1 untimed warm-up,
  Node elasticdump 6.125.1 included, `PERF_AB_CASES=1`.
- **Suite B** — low-memory restrained tests (`scripts/load/lowheap.py`), each tool's own defaults.
- **Suite C** — upstream 2M-doc sliced retrieval on ES 7.17.29.

Compare **1.5.0 to 1.4.0** on this host in this same campaign, and **each release to Node**.
The November `results/local/relcmp-20261117/` numbers may be cited as historical context only
and must be labeled as a different campaign (different date, harness, and release set). Do not
mix them into the headline tables as if they were columns from this run.

Commit docs and results only to `main`. Do not change product code, and do not move or create
tags.

---

## 2. What earlier kvmsvr1 runs actually exist

These are the committed kvmsvr1 performance artifacts, found by searching `origin/main` and
the release branches (when this handoff was written, no `v1.4` or `v1.5` kvmsvr1 result trees existed in the repository;
since 2026-12-13 see the last table row):

| When | What | Where | Host notes |
|---|---|---|---|
| 2026-11-14 | 1.1 point-in-time batch (not the full 16-engine L0) | `scripts/perf/results/v1.1-pit-kvmsvr1.md` | 27/27 pass on three plain engines |
| 2026-11-16/17 | **Full** Node / 1.0.0 / 1.1.0 / 1.2.0 comparison: Suites A, B and C | `results/local/relcmp-20261117/` (`README.md`, `REPORT.md`, `REPORT-EXTRA.md`, `driver.log`, `suite-a/`, `lowheap/`, `suite-c/`). Commit `53bb69a`, message `perf: Node, 1.0.0, 1.1.0, and 1.2.0 comparison on kvmsvr1` | Host recorded as **kvmsvr1, 56 cores, 121 GB RAM**. Published GNU release binaries, checksums verified. Harness / `edgen` / `edverify` from `main` at `5e2ee85`. Checkout path on the host was `/work/build/elasticdump-rs-fork` |
| 2026-11-15/16 | 1.1.0 RC 16-engine L0 | `scripts/perf/results/v1.1.0-rc-L0.md`, `results/local/1.1-rc.md` | **grokbox**, not kvmsvr1. 575 PASS, 1 known FAIL (ES 8.6 plain `multi-restore-p8`, later closed as harness-caused 1.3-R1) |
| 2026-12-11/12 | **Full** Node / 1.4.0 / 1.5.0 comparison: Suites A, B and C (this campaign) | `results/local/relcmp-20261211/` (`README.md`, `REPORT.md`, `REPORT-EXTRA.md`, `driver.log`, `suite-a/`, `lowheap/`, `suite-c/`). Commit `7b674b6`, message `L5-030: 1.4.0 and 1.5.0 kvmsvr1 Suite A/B/C results (1.5 vs 1.4, each vs Node)` | kvmsvr1, 56 cores, 121.5 GiB RAM, quiet host (guest-era runs discarded). Published v1.4.0 `99241a1` and v1.5.0 `9339ca4` binaries; harness from `91da110` |

Protocol for the November full run: [`project/plan/PERF-PLAN-1.0-1.2.md`](PERF-PLAN-1.0-1.2.md).
The exact driver script that wrote `driver.log` is **not in the repository**; only start/finish
lines and result directories were committed. Reconstruct the run from section 4 of that plan
and from the commands in section 6 below.

**Results of this campaign:** `results/local/relcmp-20261211/` on `main`, commit `7b674b6` (L5-030).

*Before the campaign:* **v1.4.0 and v1.5.0 have no committed full kvmsvr1 results.** That is confirmed against `main`,
`release/1.4` and `release/1.5`. (1.3.0 / 1.3.1 also have none in the repo; they are out of
scope for this campaign and are not a prerequisite.)

Do not mix grokbox walls, the 1.1 PIT subset, the November relcmp columns, or the published
32-core upstream table into this campaign's result tables.

---

## 3. Tags, SHAs and comparison columns

Peel annotated tags to the commit they name (`git rev-parse vX.Y.Z^{commit}`). These values
were checked on 2026-12-04 after `git fetch --tags`:

| Tag | Annotated tag object | Commit | Notes |
|---|---|---|---|
| `v1.4.0` | `328a45e` | `99241a1` | **Required.** Tag was moved to this commit after a base-image rebuild (HANDOFF-1.4). `main` / `release/1.4` later also have docs commit `c485d2b` (L4-033); the product tag is `99241a1` |
| `v1.5.0` | `518da98` | `9339ca4` | **Required.** Tag was moved here after the first release-build failed the behaviour diff (HANDOFF-1.5). `main` / `release/1.5` later also have docs commit `933cc9a` (L5-017); the product tag is `9339ca4` |

`searchdump --version` / `searchdump-multi --version` on the unpacked GNU binaries must print
`1.4.0` and `1.5.0` respectively. Record SHA-256 of every product binary in the report header.

**Columns to run in one campaign**, back to back, same host, same harness:

1. **Node** elasticdump **6.125.1** (pinned baseline).
2. **v1.4.0** (`99241a1`).
3. **v1.5.0** (`9339ca4`).

Do not add 1.2.0, 1.3.0 or 1.3.1 as extra columns. If you mention the November
relcmp-20261117 medians in the write-up, label them clearly as historical context from a
different campaign.

`edgen` and `edverify` are built once from **this checkout** (`main` at or after this handoff)
and used for every column. They are not the product under test. Never replace a tagged
`searchdump` / `searchdump-multi` with a checkout build.

Use the **current `main` harness** (`scripts/perf/suite.py`, `run-suite.sh`, `lowheap.py`,
`scripts/benchmark/compare-with-elasticdump.sh`). Two harness behaviours landed after the
November 1.2 run and must stay on:

- **1.3-R1 / L3-002:** target DELETEs wait for `acknowledged` and poll until 404
  (`PERF_DELETE_WAIT_S`, default 60 s; `deletes.log` per result dir).
- **1.3 decision 6 / L3-014:** for `searchdump` binaries that advertise `--serverLimits`
  (1.2 and later, detected from `--help`), Suite A single-index **data** cases also pass
  `--serverLimits=off` so the start-up probe is not timed. The result JSON records
  `rs_server_limits_off`. Multi cases already pass `--noDefaultDataFlags`. Mapping/settings
  and Node (no such flag) are unchanged. Both 1.4.0 and 1.5.0 have `--serverLimits`.

The November 1.2 Suite A sliced-dump rows were taken **before** decision 6 and include the
probe (~0.2–0.4 s, L3-007). That is one reason not to drop those walls into this campaign's
tables as if they were measured the same way.

---

## 4. Prerequisites and setup

Host: **kvmsvr1**, unless Robert names another. The November run recorded 56 cores and
121 GB RAM; re-record current `nproc`, `/proc/meminfo` and disk in the report header.
Quiet host; no other engine on the ports below; no competing cargo/build on the same CPUs
during timed runs.

Need:

- Linux, rootless **podman**, Python 3.11+, bash, curl, tar, sha256sum, git, a Rust **1.91.1**
  toolchain (`rust-toolchain.toml` pins `1.91.1`; `Cargo.toml` `rust-version = "1.91"`).
  `PATH` must put `~/.cargo/bin` first. Container builder images in the Dockerfiles are newer
  (rust 1.99); that does not change the host pin for `edgen` / `edverify`.
- npm only for the Node column, and only with `--ignore-scripts`.
- `gh` is convenient for downloading release assets; curl + the GitHub API also work.

Setup:

1. Clone or fetch https://github.com/robertgoley/searchdump-rs.git. Work on a clean
   `main` at or after this handoff. `git fetch --tags`.
   A November path of `/work/build/elasticdump-rs-fork` is historical only; use whatever
   checkout you have, and record it.
2. Isolated podman store and a private `XDG_RUNTIME_DIR`. **Never** use or prune the shared
   store (`~/.local/share/containers/storage`). The exact store path used in November was
   **not recorded** in the committed files; pick a run-local store and write it in the
   report / driver log. `CONTAINERS_STORAGE_CONF` is not honoured by some wrappers used on
   grokbox; prefer a wrapper or `PATH` that points podman at the isolated store, and confirm
   with `podman info` before the first engine.
3. Engine images come from `scripts/it/images.lock` (docker.elastic.co, docker.io bitnami
   and official OpenSearch, plus Alpine/toxiproxy helpers). They are not dhi.io product
   images. Pull them into the **isolated** store only. Do not combine `--network=host` with
   `--userns=keep-id`.
4. Ports (from PERF-PLAN; keep them unless a port is already taken, then record the change):
   - Suite A: `PERF_ENGINE_PORT=19232`
   - Suite B (`lowheap.py --port`): `19413`
   - Suite C (ES 7.17): `19242`
   - **Never** use **19222**. Do not touch other agents' containers, VMs, or the uid 100999
     OpenSearch process if one exists on this host.
   Only one suite holds `/tmp/searchdump-it.lock` at a time.
5. Install Node elasticdump **6.125.1** from `scripts/perf/node-package-lock.json` with
   `npm ci --ignore-scripts` into a directory **outside** the repo tree. Set `NODE_ED_BIN`
   to that install's `.bin` directory. Confirm `elasticdump --version` is `6.125.1`.
6. Download the published **x86_64-unknown-linux-gnu** archives for **v1.4.0** and **v1.5.0**
   from https://github.com/robertgoley/searchdump-rs/releases
   (`searchdump-rs-1.4.0-x86_64-unknown-linux-gnu.tar.gz` and
   `searchdump-rs-1.5.0-x86_64-unknown-linux-gnu.tar.gz`). Verify `SHA256SUMS` and each
   `.sha256`. Unpack each tag into its own directory (`BIN14`, `BIN15`) so `PERF_BIN_DIR`
   can point at `searchdump` and `searchdump-multi` for that version. The November run used
   published GNU binaries, not `cargo build` of the product.
7. Build harness tools once from this checkout:

   ```bash
   cargo +1.91.1 build --locked --release -p edgen -p edverify
   ```

   Copy `target/release/edgen` and `target/release/edverify` into each `PERF_BIN_DIR`
   (or a shared harness dir that every pass can see) **without** overwriting that dir's
   `searchdump` / `searchdump-multi`. Record their SHA-256 too.

A `STOP` file in the run state directory must halt between engines (and between Suite C
modes). Write the partial table from completed engines rather than waiting for all 16.

Smoke gate, before the other 15 engines (PERF-PLAN section 4): **es710-plain** only, Suite A
and Suite B, Node plus 1.4.0 and 1.5.0. If that gate is not a clean Node time plus a pass
for both release columns, stop and fix the harness. Do not start the rest. Suite C is not
part of the gate; it runs once after the gate passes.

Time: the November Node+1.0+1.1+1.2 campaign on this host ran from 2026-11-16 03:18 ET to
2026-11-17 10:40 ET (about 31 hours, 16 engines × 3 Suite A passes, plus B and C). This
campaign is Node + two release columns (16 engines × 2 Suite A passes: Node+1.4.0 together,
then 1.5.0 with `--skip-node`), so budget on the order of **two thirds of that**, roughly
**20 hours**, if nothing stalls. Suite A was roughly 25–65 minutes per engine per column
then (the Node companion pass is the long one).

---

## 5. Engine matrix, heaps, cases, reps

**Engines**, suite order, each plain then secure (16 profiles). Pinned images are in
`scripts/it/images.lock` / `scripts/perf/README.md`:

| Prefix | Engine |
|---|---|
| `es710` | ES 7.10.2 (bitnamilegacy OSS plain / official Elastic secure) |
| `es717` | official ES 7.17.29 |
| `elasticsearch8` | bitnamilegacy ES 8.6.1 |
| `es819` | official ES 8.19.23 |
| `elasticsearch` | bitnamilegacy ES 9.1.2 |
| `os13` | OpenSearch 1.3.20 |
| `os2` | pinned OpenSearch 2 (2.19.7 at the time of this handoff) |
| `os3` | pinned OpenSearch 3 (3.9.0 at the time of this handoff) |

IDs look like `os3-secure`, not `OS_TAG=3 opensearch-secure`. One engine at a time, fresh
container each pass. Confirm the locked version in `engine.json` / the report.

**Heaps (Suite A, place `box`, tier L0):** 1024 MB for every engine except OpenSearch 2 and 3,
which use **4096 MB** (`engine_heap_mb` in `scripts/perf/suite.py`). The suite raises the
container cgroup above place.box's default 6g when a 4g heap needs it (`heap*2+512` MB).

**RAM guard** (Suite A, before each engine): available memory must be at least
`int(heap_mb * multiplier) + 512 + tool_mem_mb + 256`, where `tool_mem_mb` is 1024 on
place `box`, and `multiplier` is 2 for heaps under 2048 MB and **1.5** once heap ≥ 2g.
For OpenSearch 2/3 that is `int(4096*1.5)+512+1024+256` = **7936 MB** (~7.9 GiB)
MemAvailable. A refusal is recorded as `RAM/disk resource guard refused engine`. kvmsvr1
had 121 GB in November, so this should not fire if the host is otherwise idle; it routinely
fired on grokbox. Still check `MemAvailable` before os2/os3, and do not start those engines
under memory pressure.

**Suite A cases** with `PERF_AB_CASES=1` (PERF-PLAN section 3 and `scripts/perf/README.md`):

- Node-compared (ratio = Node wall / tool wall): `dump-none`, `restore-none`, `dump-gzip`,
  `restore-gzip`, `copy`, `dump-split-none`, `restore-split-none`, `dump-split-gzip`,
  `restore-split-gzip`, `dump-small`, `restore-small`, `dump-big`, `restore-big`,
  `dump-edge`, `restore-edge`, `mapping-dump`, `mapping-restore`, `settings-dump`,
  `settings-restore`, `multi-dump-p1`, `multi-restore-p1`, `multi-dump-p4`,
  `multi-restore-p4`, `multi-dump-p8`, `multi-restore-p8`, `restore-norefresh`,
  `copy-norefresh`.
- Rust-only (ratio of 1.5.0 vs 1.4.0, labeled `× vs 1.4.0`): `dump-zstd`, `restore-zstd`,
  `dump-split-zstd`, `restore-split-zstd`, `dump-scroll-s1/s2/s4/s8`,
  `dump-pit-s1/s2/s4/s8`.

L0 datasets: logs/small/many 100,000 docs at `--limit=2000`, big 33 docs at `--limit=10`,
edge 10,000 generated. Do not change them. Multi uses 16 indices × 6,250 docs.

Reps: **1 untimed warm-up + 3 measured** (`--reps 3`). Ratio uses the median of the 3
measured reps. Walls under 0.5 s are marked `†` and stay out of the headline median.
`dump-pit-*` is `SKIP` (not FAIL) on ES 7.10 and OpenSearch 1.3. A cell is filled only when
the suite's correctness gate passed (exit 0, digests equal, no failed writes); otherwise
`FAIL` and no ratio.

Multi cases pass `--noDefaultDataFlags`, so Suite A does **not** measure 1.1-10 or
`--serverLimits=auto`. That is Suite B's job.

**Suite B** (`scripts/load/lowheap.py` on current `main`): engines
`es710,es861,es819,es912,os13,os2,os3` at heaps `256m` and `384m`, datasets `pmc` and `fat`,
operations multi dump and multi load (7 × 2 × 2 × 2 = 56 operations per tool). The
OpenSearch cells are **not** in the script's default `--engines` list; you must pass them.
Tool invocations:

| Column | How |
|---|---|
| Node 6.125.1 | `multielasticdump` defaults (1.0-sized pages). A Node OOM is a result; restart the node before the next tool |
| 1.4.0 and 1.5.0 (both have `--serverLimits`) | `python3 scripts/load/lowheap.py --engines es710,es861,es819,es912,os13,os2,os3 --mode auto` and `PERF_BIN_DIR` for that release. `auto` is the product default; do not pass `off` |

A dead node is `OOM` or `FAIL`, not a time. If an OpenSearch image will not boot at 384m,
record `NO_BOOT` and continue. Port 19413. Restart the node after an OOM before the next tool.

**Suite C:** `scripts/benchmark/compare-with-elasticdump.sh` on official ES 7.17.29, 2M
synthetic docs, 2 primary shards, 0 replicas, force-merged to 1 segment, `--limit 10000`,
heap 4 GB (8 GB only if the first seed hits a circuit breaker; record which). Seed once;
all three columns (Node, 1.4.0, 1.5.0) read that same index. Required rows are in PERF-PLAN
section 1 (unsliced scroll/PIT, 1-core and 4-core pins, scroll `--slices 2`, PIT
`--slices 16`). Sliced rows are compared to **unsliced Node** of the same search type and
must be labeled `sliced vs unsliced Node`. 1 untimed warm-up + mean of 2 measured runs.
November's first Suite C attempt mis-dispatched `searchdump-rs` to the Node runner; the
committed numbers are the rerun after that fix. Watch for the same mistake.

Historical context only (different campaign, do not paste into this run's tables): the
November Suite A median versus Node on walls ≥ 0.5 s (400 cases) was
**1.89× / 2.04× / 2.01×** (1.0 / 1.1 / 1.2). One 1.2 case was slower than Node:
OpenSearch 3 plain `multi-restore-p8` (7.8 s Node, 17.0 s 1.2).

---

## 6. Exact commands

Set names and paths for your checkout and binary dirs, then follow this order. One engine
at a time. Fresh engine each release column. Node and 1.4.0 share one engine start (the
suite has no node-only switch): run that pass **without** `--skip-node` and keep both the
Node rows and the 1.4.0 Rust rows from the same seed. 1.5.0 uses `--skip-node` and a fresh
engine. Say so in the report.

```bash
# Environment (adjust paths). Isolated podman store already on PATH / XDG_RUNTIME_DIR.
export PERF_ENGINE_PORT=19232
export NODE_ED_BIN=/path/to/node-ed/node_modules/.bin
# BIN14 and BIN15 each contain that tag's searchdump + searchdump-multi
# plus this checkout's edgen and edverify.

# --- Suite A, per engine ---
# 1) Node + 1.4.0 (keep Node rows and the 1.4.0 Rust rows)
PERF_BIN_DIR=$BIN14 PERF_AB_CASES=1 PERF_HOST_ID=kvmsvr1-relcmp-14 \
  bash scripts/perf/run-suite.sh --host-tools --tier L0 --place box --reps 3 \
  --engines "$ENGINE"

# 2) 1.5.0, skip Node, same engine id, immediately after
PERF_BIN_DIR=$BIN15 PERF_AB_CASES=1 PERF_HOST_ID=kvmsvr1-relcmp-15 \
  bash scripts/perf/run-suite.sh --host-tools --tier L0 --place box --reps 3 \
  --skip-node --engines "$ENGINE"
```

Pass directories under the result tree are `14` (Node + 1.4.0) and `15` (1.5.0). Do not
reuse the November `10` / `11` / `12` names.

Engine list:

```text
es710-plain es710-secure es717-plain es717-secure
elasticsearch8-plain elasticsearch8-secure es819-plain es819-secure
elasticsearch-plain elasticsearch-secure
os13-plain os13-secure os2-plain os2-secure os3-plain os3-secure
```

Copy each pass's `combined.json` and `summary.md` out of `results/perf/<timestamp>-<pid>/`
into the campaign tree (`results/local/relcmp-YYYYMMDD/suite-a/<engine>/<pass>/`). You may
delete the bulky `work/` subdirs (raw dumps, podman store) after the JSON/markdown are safe;
do not commit those.

```bash
# --- Suite B (after Suite A, or after the es710-plain smoke gate) ---
# Port 19413. One tool at a time. Restart the node after an OOM.
PERF_BIN_DIR=$BIN14 python3 scripts/load/lowheap.py \
  --engines es710,es861,es819,es912,os13,os2,os3 --mode auto --port 19413
PERF_BIN_DIR=$BIN15 python3 scripts/load/lowheap.py \
  --engines es710,es861,es819,es912,os13,os2,os3 --mode auto --port 19413
# Keep lowheap/1.4.0.json and lowheap/1.5.0.json.
# Node is a separate driver on the same seeded cells; follow PERF-PLAN section 4
# and the November lowheap/ layout (lowheap/node.json). A Node OOM does not fail
# the release columns.
```

The November Node Suite B driver is not a committed script (only `lowheap/node.json` and
`driver.log` lines `START B node` / `DONE B node rc=0` exist). If you cannot find that
driver on the host, say so in the report and record how you invoked Node.

```bash
# --- Suite C, after the es710-plain gate, on its own port 19242 ---
# Seed only. Named index, do not time, do not delete afterwards.
BENCH_INDEX_NAME=searchdump-relcmp-2m BENCH_DOCS=2000000 \
BENCH_WARMUP_RUNS=0 BENCH_MEASURED_RUNS=0 BENCH_KEEP_ARTIFACTS=1 \
  bash scripts/benchmark/compare-with-elasticdump.sh \
  --es-url "$ES717_URL" --rs-bin "$BIN14/searchdump" \
  --elasticdump-cmd "$NODE_ED"

# Then Node unsliced scroll and PIT (no pin, then 1-core, then 4-core);
# then 1.4.0 and 1.5.0 on that same index: unsliced, then
# --rs-slices 2 --search-types scroll, then --rs-slices 16 --search-types pit.
# Workers match slices. No pin on the sliced rows.
# PERF-PLAN said the driver must gain BENCH_REUSE_INDEX=1 and BENCH_TOOLS=node|rs
# (or an equivalent wrapper). As of main 933cc9a those two variables are still
# absent from scripts/benchmark/compare-with-elasticdump.sh. BENCH_INDEX_NAME
# without BENCH_ALLOW_DELETE=1 already refuses to delete a named index, so a
# wrapper that seeds once and then invokes the script per tool (without
# reseeding) is required. Record the wrapper.
```

Keep a `driver.log` with ISO-8601 start/finish lines and exit codes, like
`results/local/relcmp-20261117/driver.log`.

**`scripts/perf/release-eval.sh`** is a later single-release L0 + optional Node driver
(`scripts/perf/RELEASE-EVAL.md`). It is **not** what the November kvmsvr1 campaign used,
it does not run Suite B or C, and `scripts/perf/results/release-eval/` has no committed
host results. Prefer the PERF-PLAN / `run-suite.sh` flow above so 1.4 and 1.5 are measured
the same way. If you use release-eval for a Suite A smoke, do not pass `--push`, and do
not open a PR (see section 8).

Report shape: follow PERF-PLAN section 2, but with three columns (Node, 1.4.0, 1.5.0):
headline median table (1.5 vs 1.4, and each vs Node), per-engine L0 tables, low-mem pass
counts and timings, Suite C docs/s · MiB/s · wall × · CPU ×. Header: host, date, SHAs,
binary hashes, Node version, reps, place, heaps, harness git SHA, `rs_server_limits_off`.
`scripts/perf/relcmp_report.py` can emit a supplementary report, but it is **hardcoded**
for the November `10` / `11` / `12` (1.0 / 1.1 / 1.2) layout. Do not run it unchanged
against a 1.4/1.5 tree. Adapting it on `main` is a harness-only change; product code stays
frozen.

Suggested output tree (date = the day the campaign starts):

```text
results/local/relcmp-YYYYMMDD/
  README.md          # host, tags, SHAs, hashes, protocol pointer, headline
  REPORT.md          # per-engine tables, low-mem, Suite C
  REPORT-EXTRA.md    # optional group headlines / outliers
  driver.log
  suite-a/<engine>/14/{combined.json,summary.md}   # Node + 1.4.0
  suite-a/<engine>/15/{combined.json,summary.md}   # 1.5.0 --skip-node
  lowheap/node.json
  lowheap/1.4.0.json
  lowheap/1.5.0.json
  suite-c/           # measured-run TSVs, not the 2M raw corpus
```

Do not commit raw dump files, the isolated podman store, downloaded archives, or
`target/` / `.vendor/`.

---

## 7. Known pitfalls

**Box or VM pause / resume (grokbox, 1.1 RC).** On grokbox, sessions paused and engines
only progressed while a session was active. After a resume, podman “refresh” lost track
of still-running engine containers (`Refreshing container … acquiring lock … file exists`).
The driver's reaper only matched its own `XDG_RUNTIME_DIR`; leftover ES servers kept
running under a different runtime dir. kvmsvr1 is a large always-on host, but if it
reboots or podman loses containers, treat leftovers the same way.

**Killing leftover servers: by PID only, in your isolated store / runtime dir.** Identify
the leftover engine's java / conmon / pasta PIDs (and the listen port), kill those PIDs,
and only then reuse the port. Do not `podman system prune` on the shared store. Do not
kill other agents' containers. Do not use port 19222. After a kill, confirm
`ss -ltn` shows the port free and `MemAvailable` has recovered.

**RAM guard (OpenSearch 2 and 3).** See section 5. A refusal is not a product failure.
Free memory or wait; do not lower the 4096 MB heap to sneak the engine past the guard.

**1.3-R1 harness DELETE race.** The 1.1.0 RC on grokbox failed ES 8.6 plain
`multi-restore-p8` with “target index deleted and re-created” (TST-BRK-SRV-008). Closed
2026-11-17 as harness-caused: Suite A used to DELETE `perf-dst-*` without awaiting
`acknowledged` or a 404. The wait is in the current harness (L3-002); 63 ES 8.6.1
restores on grokbox had 0 failures (L3-009). Details: [`REVIEW-1.3.md`](REVIEW-1.3.md).
If the detector fires again on 1.4/1.5, keep the detector, inspect `deletes.log` and
child logs, and do not patch product code. Note it in the report.

**Suite C Node-runner mis-dispatch.** Happened once in November; the committed Suite C
table is the rerun. Confirm each timed command is the tool you think it is.

**`--serverLimits` probe in old 1.2 Suite A rows.** See section 3. Those November walls
are historical context only.

**Credentials.** Secure engines use the throwaway passwords from `scripts/it/up.sh`.
Do not write them into the results tree. All secure timing cells disable certificate
verification (suite policy); that measures TLS/auth overhead, not PKI.

**Do not run `npm install` scripts.** Use `npm ci --ignore-scripts`.

---

## 8. Where and how to commit the results

- Branch: **`main` only**. Do not merge into `release/1.4`, `release/1.5`, or any other
  branch. No pull requests.
- One squashed commit (or a small number of results-only commits if you must split a
  mid-run check-in; prefer one when the campaign is complete).
- Message convention on current `main` is `L5-NNN:` (this revised handoff is **L5-019**,
  so the results commit should be the next free number after whatever has landed by then,
  e.g. `L5-020`). Example:
  `L5-020: 1.4.0 and 1.5.0 kvmsvr1 Suite A/B/C results (1.5 vs 1.4, each vs Node)`.
  The November comparison used a `perf:` subject instead; either is readable, but
  `L5-NNN:` matches current main.
- `git add` **named paths only** (the `results/local/relcmp-YYYYMMDD/` tree, and a short
  pointer in `scripts/perf/results/` only if you add one). Never `git add -A`.
- Run `scripts/sup/secret-scan.sh` before every push and check its exit status.
- **Normal push only.** No force-push, no retag, no new tags, no branch deletion.
- Do not update `TESTING-COMPLETED.md` or run `/workspace/l808n/track.py` unless that
  convention has been revived; those files last moved with 1.1 (`L-823`) and later L2/L3/L4/L5
  work did not use `track.py`.

Do not change `src/`, `Cargo.toml` / `Cargo.lock`, Dockerfiles, or any tagged commit.
Harness-only report-script tweaks on `main` are allowed if needed to emit the tables;
keep them in a separate docs/harness commit, not mixed with a silent product change.

---

## 9. Success criteria

- Smoke gate on es710-plain (Suite A and B, Node + 1.4.0 + 1.5.0) is clean before the
  other 15 engines start.
- Suite A has a result for all 16 engines and both release columns (PASS, SKIP, or a
  documented FAIL/REFUSED). That is 32 planned Suite A passes (16 engines × 2). Every
  planned pass is `rc=0`, or the failure is explained.
- Suite B has 7 engines × 2 heaps recorded for Node, 1.4.0 and 1.5.0, including OpenSearch
  cells, with pass/fail/OOM/NO_BOOT explicit.
- Suite C has the eight required rows (or a documented script limitation) on the same
  2M index for Node, 1.4.0 and 1.5.0, with the Node-runner dispatch checked.
- README/REPORT header records host, dates, tag SHAs, binary hashes, Node 6.125.1,
  harness SHA, heaps, reps, and `rs_server_limits_off`.
- Headline medians: 1.5.0 versus 1.4.0, and each versus Node (walls ≥ 0.5 s). Every case
  more than 25% slower than 1.4.0, and every case slower than Node, is listed.
- Results committed to `main` with a normal push; no product code change; no tags touched.

---

## 10. What to report back

- Link to the results commit and the README/REPORT.
- Headline Suite A medians of 1.5.0 versus 1.4.0, and of each versus Node; pass/fail
  counts; the list of slowdowns (>25% vs 1.4.0, or slower than Node).
- Suite B pass counts per tool (n/56) and any OOM/NO_BOOT cells.
- Suite C docs/s and wall/CPU ratios for unsliced Node, scroll `--slices 2`, and PIT
  `--slices 16`, for both 1.4.0 and 1.5.0.
- Any 1.3-R1 detector hits, RAM-guard refusals, leftover servers, or Suite C dispatch
  issues.
- Anything you could not confirm (missing Node Suite B driver, `BENCH_REUSE_INDEX`
  flags, and so on).

---

## 11. Standing rules

- Normal pushes only. No force-push, no retag, no new tags, no PRs, no deleting branches.
  The existing `v1.4.0` and `v1.5.0` tags stay where they are (`99241a1` and `9339ca4`).
- Code is frozen for those tags: no product code changes and no “fix it and rerun on a
  new SHA” substitutions. Measure the published GNU binaries.
- Never print, log or commit the dhi.io token or any other secret. Credentials appear in
  the repo only as blank variable references. (This campaign pulls engine images from
  docker.io / docker.elastic.co, not dhi.io, but the rule still stands if you log in for
  anything else.)
- No AWS and no real B2 without Robert's approval.
- Never commit `target/` or `.vendor/`.
- Isolated podman store only. Do not touch other agents' containers or the shared store.
- Treat upstream / Node package code as untrusted; never run npm install scripts.
- Use sudo only for already approved scopes.

---

## 12. Gaps this handoff could not confirm

- The November relcmp **driver script** itself was never committed (only `driver.log`).
- The November **isolated podman store path** and the **Node Suite B driver** were not
  recorded in the repo.
- `BENCH_REUSE_INDEX` and `BENCH_TOOLS` were never added to
  `scripts/benchmark/compare-with-elasticdump.sh` (checked on `main` at `933cc9a`).
  `BENCH_INDEX_NAME` without `BENCH_ALLOW_DELETE=1` does refuse to delete a named
  index; you still need a wrapper to run Node and each release against the same seed.
- kvmsvr1 hardware, podman version and free disk **today** (November recorded 56 cores /
  121 GB RAM).

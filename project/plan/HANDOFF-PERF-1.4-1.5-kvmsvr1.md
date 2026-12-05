# Handoff: 1.4.0 and 1.5.0 performance runs on kvmsvr1

Self-contained pickup document for a local agent on **kvmsvr1**. No prior context is required.
Written 2026-12-04 (America/New_York) from `main` at `933cc9a` after reading the earlier
kvmsvr1 method and confirming what results are actually in the repo.
Owner: Robert Goley. Repo: https://github.com/robertgoley/searchdump-rs.

Robert (2026-12-04, t122u): the 1.4 and 1.5 releases did not get a full performance test on
kvmsvr1. Run those tests there the same way earlier releases were tested.

---

## 1. Goal

On **kvmsvr1**, measure published **v1.4.0** and **v1.5.0** with the same three-suite protocol
used for Node / 1.0.0 / 1.1.0 / 1.2.0 in November 2026:

- **Suite A** — regular L0 speed suite, 16 engines, 3 measured reps after 1 untimed warm-up,
  Node elasticdump 6.125.1 included, `PERF_AB_CASES=1`.
- **Suite B** — low-memory restrained tests (`scripts/load/lowheap.py`), each tool's own defaults.
- **Suite C** — upstream 2M-doc sliced retrieval on ES 7.17.29.

Compare each new column to **Node** and to a **previous-release kvmsvr1 baseline** from the
same campaign (see section 3). Commit docs and results only to `main`. Do not change product
code, and do not move or create tags.

---

## 2. What earlier kvmsvr1 runs actually exist

These are the committed kvmsvr1 performance artifacts, found by searching `origin/main` and
the release branches (no other `relcmp-*` or `v1.3`/`v1.4`/`v1.5` kvmsvr1 result trees exist
in the repository):

| When | What | Where | Host notes |
|---|---|---|---|
| 2026-11-14 | 1.1 point-in-time batch (not the full 16-engine L0) | `scripts/perf/results/v1.1-pit-kvmsvr1.md` | 27/27 pass on three plain engines |
| 2026-11-16/17 | **Full** Node / 1.0.0 / 1.1.0 / 1.2.0 comparison: Suites A, B and C | `results/local/relcmp-20261117/` (`README.md`, `REPORT.md`, `REPORT-EXTRA.md`, `driver.log`, `suite-a/`, `lowheap/`, `suite-c/`). Commit `53bb69a`, message `perf: Node, 1.0.0, 1.1.0, and 1.2.0 comparison on kvmsvr1` | Host recorded as **kvmsvr1, 56 cores, 121 GB RAM**. Published GNU release binaries, checksums verified. Harness / `edgen` / `edverify` from `main` at `5e2ee85`. Checkout path on the host was `/work/build/elasticdump-rs-fork` |
| 2026-11-15/16 | 1.1.0 RC 16-engine L0 | `scripts/perf/results/v1.1.0-rc-L0.md`, `results/local/1.1-rc.md` | **grokbox**, not kvmsvr1. 575 PASS, 1 known FAIL (ES 8.6 plain `multi-restore-p8`, later closed as harness-caused 1.3-R1) |

Protocol for the November full run: [`project/plan/PERF-PLAN-1.0-1.2.md`](PERF-PLAN-1.0-1.2.md).
The exact driver script that wrote `driver.log` is **not in the repository**; only start/finish
lines and result directories were committed. Reconstruct the run from section 4 of that plan
and from the commands in section 7 below.

**1.3.0, 1.3.1, 1.4.0 and 1.5.0 have no committed full kvmsvr1 results.** That is confirmed
against `main`, `release/1.3`, `release/1.4` and `release/1.5`. 1.4 and 1.5 are the releases
Robert asked to test. 1.3 is a related gap:

- The 1.3.0 CHANGELOG and [`project/release/RELEASE-NOTES-1.3.md`](../release/RELEASE-NOTES-1.3.md)
  say the kvmsvr1 Suite A/B/C runs and the 1.3-G retest would be run **after** tagging, with
  results going to `results/local/`. No such tree was ever committed.
- FEATURES-TODO **1.3-G** is still open (deferred to a post-release retest on kvmsvr1:
  alternating 1.1 / 1.2 / 1.3 plus `scripts/perf/stall_loop.py`).
- Before looking only at 1.4/1.5, check the kvmsvr1 disk for an unpublished 1.3 result
  directory. If you find one, commit it first (docs/results only) and use it as the
  previous-release baseline. If you do not, include **v1.3.1** in this same campaign
  (section 3) so 1.4.0 has a same-host previous-release column. Do not invent 1.3 numbers
  from grokbox or from the November 1.2 column alone.

Do not mix grokbox walls, the 1.1 PIT subset, or the published 32-core upstream table with
these kvmsvr1 numbers.

---

## 3. Tags, SHAs and comparison columns

Peel annotated tags to the commit they name (`git rev-parse vX.Y.Z^{commit}`). These values
were checked on 2026-12-04 after `git fetch --tags`:

| Tag | Annotated tag object | Commit | Notes |
|---|---|---|---|
| `v1.0.0` | `4f0c698` | `1d0ac2d` | Already a column in relcmp-20261117 |
| `v1.1.0` | `f5aa90e` | `47a73cc` | Already a column in relcmp-20261117. **Do not move or retag.** |
| `v1.2.0` | `c513a66` | `5e2ee85` | Already a column in relcmp-20261117. Last committed full kvmsvr1 release column |
| `v1.3.0` | `43fa150` | `f6f8358` | No committed kvmsvr1 results. Optional extra column (see below) |
| `v1.3.1` | `1831b64` | `ac8d8c4` | No committed kvmsvr1 results. Security/dependency and image-base patch; **no `src/` changes** versus 1.3.0 (`url` 2.5.9 and related lockfile bumps only) |
| `v1.4.0` | `328a45e` | `99241a1` | **Required.** Tag was moved to this commit after a base-image rebuild (HANDOFF-1.4). `main` / `release/1.4` later also have docs commit `c485d2b` (L4-033); the product tag is `99241a1` |
| `v1.5.0` | `518da98` | `9339ca4` | **Required.** Tag was moved here after the first release-build failed the behaviour diff (HANDOFF-1.5). `main` / `release/1.5` are at `933cc9a` (L5-017 docs on top of the tag) |

`searchdump --version` / `searchdump-multi --version` on the unpacked GNU binaries must print
`1.4.0` and `1.5.0` respectively. Record SHA-256 of every product binary in the report header.

**Columns to run in one campaign**, back to back, same host, same harness:

1. **Node** elasticdump **6.125.1** (pinned baseline).
2. **Previous-release baseline.** Prefer **v1.3.1** (`ac8d8c4`) if no unpublished 1.3 kvmsvr1
   results are already on the host. Re-running **v1.2.0** as well is useful continuity with
   relcmp-20261117, but is not a substitute for a 1.3.1 column if 1.3 was never measured here.
   v1.3.0 is optional: it has no `src/` diff versus 1.3.1, only dependency/image patches.
3. **v1.4.0** (`99241a1`).
4. **v1.5.0** (`9339ca4`).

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
  and Node / 1.0 / 1.1 (no such flag) are unchanged.

The November 1.2 Suite A sliced-dump rows were taken **before** decision 6 and include the
probe (~0.2–0.4 s, L3-007). If you re-run 1.2.0 with this harness, say so in the report
and do not treat a small dump-side improvement as a product change.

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
   `main` at or after this handoff (`933cc9a` plus this file). `git fetch --tags`.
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
6. Download the published **x86_64-unknown-linux-gnu** archives for each tag you will
   measure from https://github.com/robertgoley/searchdump-rs/releases (for example
   `searchdump-rs-1.4.0-x86_64-unknown-linux-gnu.tar.gz` and
   `searchdump-rs-1.5.0-x86_64-unknown-linux-gnu.tar.gz`). Verify `SHA256SUMS` and each
   `.sha256`. Unpack each tag into its own directory (`BIN13`, `BIN14`, `BIN15`, …) so
   `PERF_BIN_DIR` can point at `searchdump` and `searchdump-multi` for that version.
   The November run used published GNU binaries, not `cargo build` of the product.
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
and Suite B, every column you intend to keep. If that gate is not a clean Node time plus a
pass for each release column, stop and fix the harness. Do not start the rest. Suite C is
not part of the gate; it runs once after the gate passes.

Time: the November Node+1.0+1.1+1.2 campaign on this host ran from 2026-11-16 03:18 ET to
2026-11-17 10:40 ET (about 31 hours) including Suite B and C. A 1.3.1+1.4.0+1.5.0 campaign
with Node is the same shape; budget on the order of a day or more. Suite A was roughly
25–65 minutes per engine per column then (Node+1.0 together was the long pass).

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
- Rust-only (ratio vs the previous-release Rust column, or vs 1.2.0 / 1.3.1 if that is the
  left-most Rust column; label the baseline): `dump-zstd`, `restore-zstd`,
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
| 1.3.1 / 1.4.0 / 1.5.0 (all have `--serverLimits`) | `python3 scripts/load/lowheap.py --engines es710,es861,es819,es912,os13,os2,os3 --mode auto` and `PERF_BIN_DIR` for that release. `auto` is the product default; do not pass `off` |
| If you also run 1.1.0 | `--mode none` (no `--serverLimits` flag) |
| If you also run 1.0.0 or a 1.1-10 regression | `--regression` or the 1.0 flags described in PERF-PLAN |

A dead node is `OOM` or `FAIL`, not a time. If an OpenSearch image will not boot at 384m,
record `NO_BOOT` and continue. Port 19413. Restart the node after an OOM before the next tool.

**Suite C:** `scripts/benchmark/compare-with-elasticdump.sh` on official ES 7.17.29, 2M
synthetic docs, 2 primary shards, 0 replicas, force-merged to 1 segment, `--limit 10000`,
heap 4 GB (8 GB only if the first seed hits a circuit breaker; record which). Seed once;
all columns read that same index. Required rows are in PERF-PLAN section 1 (unsliced
scroll/PIT, 1-core and 4-core pins, scroll `--slices 2`, PIT `--slices 16`). Sliced rows
are compared to **unsliced Node** of the same search type and must be labeled
`sliced vs unsliced Node`. 1 untimed warm-up + mean of 2 measured runs. November's first
Suite C attempt mis-dispatched `searchdump-rs` to the Node runner; the committed numbers
are the rerun after that fix. Watch for the same mistake.

The November headline, for orientation only (do not paste into the new report as if they
were this run): Suite A median versus Node on walls ≥ 0.5 s (400 cases) was
**1.89× / 2.04× / 2.01×** (1.0 / 1.1 / 1.2). One 1.2 case was slower than Node:
OpenSearch 3 plain `multi-restore-p8` (7.8 s Node, 17.0 s 1.2) — that is 1.3-G.

---

## 6. Exact commands

Set names and paths for your checkout and binary dirs, then follow this order. One engine
at a time. Fresh engine each release column. Node and the first Rust column may share one
engine start (the suite has no node-only switch): run that pass **without** `--skip-node`
and keep both the Node rows and that Rust column from the same seed. Later columns use
`--skip-node` and a fresh engine. Say so in the report.

```bash
# Environment (adjust paths). Isolated podman store already on PATH / XDG_RUNTIME_DIR.
export PERF_ENGINE_PORT=19232
export NODE_ED_BIN=/path/to/node-ed/node_modules/.bin
# BIN13, BIN14, BIN15 each contain that tag's searchdump + searchdump-multi
# plus this checkout's edgen and edverify.

# --- Suite A, per engine, example with 1.3.1 as the Node companion column ---
# 1) Node + 1.3.1 (keep Node rows and the 1.3.1 Rust rows)
PERF_BIN_DIR=$BIN13 PERF_AB_CASES=1 PERF_HOST_ID=kvmsvr1-relcmp-13 \
  bash scripts/perf/run-suite.sh --host-tools --tier L0 --place box --reps 3 \
  --engines "$ENGINE"

# 2) 1.4.0 and 1.5.0, skip Node, same engine id, immediately after
PERF_BIN_DIR=$BIN14 PERF_AB_CASES=1 PERF_HOST_ID=kvmsvr1-relcmp-14 \
  bash scripts/perf/run-suite.sh --host-tools --tier L0 --place box --reps 3 \
  --skip-node --engines "$ENGINE"
PERF_BIN_DIR=$BIN15 PERF_AB_CASES=1 PERF_HOST_ID=kvmsvr1-relcmp-15 \
  bash scripts/perf/run-suite.sh --host-tools --tier L0 --place box --reps 3 \
  --skip-node --engines "$ENGINE"
```

If you also re-run 1.2.0, insert it as an extra `--skip-node` pass (or make 1.2.0 the
Node companion column and run 1.3.1 with `--skip-node`). Layout under the result tree
should name the pass directories clearly (`13` / `14` / `15`, or `12` / `14` / `15`);
do not reuse the November `10` / `11` / `12` letters unless those tags are actually
what you ran.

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
PERF_BIN_DIR=$BIN13 python3 scripts/load/lowheap.py \
  --engines es710,es861,es819,es912,os13,os2,os3 --mode auto --port 19413
# Repeat with BIN14 and BIN15. Keep each lowheap.json.
# Node is a separate driver on the same seeded cells; follow PERF-PLAN section 4
# and the November lowheap/ layout. A Node OOM does not fail the release columns.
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
  --es-url "$ES717_URL" --rs-bin "$BIN13/searchdump" \
  --elasticdump-cmd "$NODE_ED"

# Then Node unsliced scroll and PIT (no pin, then 1-core, then 4-core);
# then each release on that same index: unsliced, then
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
host results. Prefer the PERF-PLAN / `run-suite.sh` flow above so 1.4/1.5 are comparable
to relcmp-20261117. If you use release-eval for a Suite A smoke, do not pass `--push`,
and do not open a PR (see section 10).

Report shape: PERF-PLAN section 2 (headline median table, per-engine L0 tables, low-mem
pass counts and timings, Suite C docs/s · MiB/s · wall × · CPU ×). Header: host, date,
SHAs, binary hashes, Node version, reps, place, heaps, harness git SHA, `rs_server_limits_off`.
`scripts/perf/relcmp_report.py` can emit a supplementary report, but it is **hardcoded**
for the November `10` / `11` / `12` (1.0 / 1.1 / 1.2) layout. Do not run it unchanged
against a 1.3/1.4/1.5 tree. Adapting it on `main` is a harness-only change; product
code stays frozen.

Suggested output tree (date = the day the campaign starts):

```text
results/local/relcmp-YYYYMMDD/
  README.md          # host, tags, SHAs, hashes, protocol pointer, headline
  REPORT.md          # per-engine tables, low-mem, Suite C
  REPORT-EXTRA.md    # optional group headlines / outliers
  driver.log
  suite-a/<engine>/<pass>/{combined.json,summary.md}
  lowheap/*.json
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

**1.3-G (OpenSearch 3 plain, 1.2.0 slower than Node on a few cases).** Still open. The
post-release retest (alternating 1.1 / 1.2 / 1.3 plus `stall_loop.py`) was never
committed. If Suite A on os3-plain again shows a large multi-restore or settings/mapping
restore regression versus Node or versus 1.1, keep the traces and, if time allows, run
the alternating test and `scripts/perf/stall_loop.py` after the main campaign. Do not
block committing 1.4/1.5 results on that extra test.

**Suite C Node-runner mis-dispatch.** Happened once in November; the committed Suite C
table is the rerun. Confirm each timed command is the tool you think it is.

**`--serverLimits` probe in old 1.2 Suite A rows.** See section 3.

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
- Message convention on current `main` is `L5-NNN:` (latest is **L5-017** at `933cc9a`;
  this handoff is **L5-018**, so the results commit should be the next free number after
  whatever has landed by then, e.g. `L5-019`). Example:
  `L5-019: 1.4.0 and 1.5.0 kvmsvr1 Suite A/B/C results (vs Node and 1.3.1)`.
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

- Smoke gate on es710-plain (Suite A and B, every campaign column) is clean before the
  other 15 engines start.
- Suite A has a result for all 16 engines and every campaign column (PASS, SKIP, or a
  documented FAIL/REFUSED). 48/48 exit 0 was the November bar for three Rust columns;
  the same idea applies (every planned pass `rc=0`, or an explained failure).
- Suite B has 7 engines × 2 heaps recorded per tool, including OpenSearch cells, with
  pass/fail/OOM/NO_BOOT explicit.
- Suite C has the eight required rows (or a documented script limitation) on the same
  2M index, with the Node-runner dispatch checked.
- README/REPORT header records host, dates, tag SHAs, binary hashes, Node 6.125.1,
  harness SHA, heaps, reps, and `rs_server_limits_off`.
- Headline medians versus Node (walls ≥ 0.5 s) and versus the previous-release column;
  every case more than 25% slower than the previous release (and every case slower than
  Node) is listed.
- Results committed to `main` with a normal push; no product code change; no tags touched.

---

## 10. What to report back

- Link to the results commit and the README/REPORT.
- Headline Suite A medians versus Node and versus the previous-release column; pass/fail
  counts; the list of slowdowns (>25% vs previous, or slower than Node).
- Suite B pass counts per tool (n/56) and any OOM/NO_BOOT cells.
- Suite C docs/s and wall/CPU ratios for unsliced Node, scroll `--slices 2`, and PIT
  `--slices 16`.
- Whether 1.3.0/1.3.1 results were found on the host or had to be run in this campaign.
- Any 1.3-R1 detector hits, 1.3-G-like os3-plain outliers, RAM-guard refusals, leftover
  servers, or Suite C dispatch issues.
- Anything you could not confirm (missing Node Suite B driver, `BENCH_REUSE_INDEX`
  flags, unpublished 1.3 trees, and so on).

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
- Whether a 1.3 / 1.3.1 kvmsvr1 run was done and left only on the host. The repo has
  none. This handoff therefore asks you to look on the host and, if nothing is there,
  to include v1.3.1 in the campaign.
- kvmsvr1 hardware, podman version and free disk **today** (November recorded 56 cores /
  121 GB RAM).

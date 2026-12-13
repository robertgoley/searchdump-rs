# Node / 1.4.0 / 1.5.0 comparison (kvmsvr1, 2026-12-11/12)

Host `kvmsvr1`, 56 cores, MemTotal 121.5 GiB, 2.5 TB free on `/`. America/New_York. Published runs started 2026-12-11 22:09 ET, after the libvirt guests were shut down, and finished 2026-12-12 21:14 ET. MemAvailable during those runs was about 110–116 GiB.

Checkout used to run the harness: `/work/build/elasticdump-rs-main` at `91da110fad10946642c0b7c7fe746bb233f2e8c9`. `edgen` and `edverify` were built there with Rust 1.91.1. They are not the product under test. Results are committed later onto `origin/main` `3ae55d0`.

Tags, peeled commits, not the later docs commits:

- Node elasticdump 6.125.1 (`npm ci --ignore-scripts`)
- v1.4.0 `99241a1209cc0ca1177ae4a34560debbc09c46e3`
- v1.5.0 `9339ca42db46cf4a66b38854008d10472cf4f21e`

Binary SHA-256:

- 1.4.0 searchdump `04247343285289d80f181f8f1d9b6f067d441a383d45ec967410f95e4d6ac943`
- 1.4.0 searchdump-multi `91820ad176fa9c18efb09754cbb93ce0bb3ec15c62e05d7876bd20164045e3f4`
- 1.5.0 searchdump `f0173c78d0819cc257b77a1183ded7d38a04e585f306828cd168decb6c0d23d0`
- 1.5.0 searchdump-multi `81363e9a9f5cb8eb9cf24a6b171663288c55b1787576816f509b600ae5a77ad1`
- edgen `ffec1c6bff0684afa5f98e8c0a9c8c0a06d5b4500df74bf5db5ad3fb292e9e7e`
- edverify `821b900de4e71869dcec08fa96bd415aa359b963f77b6f86f8ed72a12ddfbeb0`

Isolated podman graphroot `/var/tmp/relcmp-20261211/podman-root` (root session, so not rootless). The system store was not used or pruned. Ports: Suite A `19232`, Suite B `19413`, Suite C `19242`. Never `19222`. Place `box`, tier L0, 1 untimed warm-up + 3 measured reps. Suite A heap 1024 MB, except OpenSearch 2 and 3 at 4096 MB. `rs_server_limits_off` is true on every Suite A pass. Pass `14` is Node + 1.4.0 on one seed. Pass `15` is 1.5.0 with `--skip-node`.

Node Suite B used the host driver `/work/relcmp/lowheap-node.py`, copied to the run directory so it imported this checkout's `lowheap.py`. It invokes `multielasticdump` with no extra sizing flags. Suite C used a recorded wrapper, `/var/tmp/relcmp-20261211/compare-with-elasticdump.sh`, copied from this repo's script with `BENCH_REUSE_INDEX`, `BENCH_SKIP_NODE`, `BENCH_SKIP_RS`, and a dispatch fix so `searchdump-rs` is not sent to the Node runner. Each timed argv was logged.

Protocol: `project/plan/PERF-PLAN-1.0-1.2.md` and `project/plan/HANDOFF-PERF-1.4-1.5-kvmsvr1.md`, three columns only. Ratios are Node wall / tool wall unless noted. Do not mix these numbers with `results/local/relcmp-20261117/` or grokbox walls.

## What is in this directory

- `REPORT.md` — per-engine L0 tables, Suite B notes, Suite C table.
- `REPORT-EXTRA.md` — group medians and the slowdown list.
- `suite-a/<engine>/<14|15>/` — `combined.json` and `summary.md`.
- `lowheap/` — `node.json`, `1.4.0.json`, `1.5.0.json`.
- `suite-c/` — measured-run TSVs. Each measured row has 2,000,000 lines.
- `driver.log` — start/finish times and exit codes.

Raw dumps, the podman store, and the guest-era Suite A copies were not committed. Those guest-era runs (12:48–19:31 ET on 11 Dec, with four libvirt guests up) were replaced by the quiet-host rerun before publication.

## Headline

Suite A, 16 engines, 32/32 passes `rc=0`, 0 searchdump failures. No RAM-guard refusal. No 1.3-R1 detector hit.

Median versus Node on walls at least 0.5 s: **1.89×** for 1.4.0 (321 cases) and **1.92×** for 1.5.0 (322 cases). No case with both walls at least 0.5 s was slower than Node.

1.5.0 versus 1.4.0, ratio = 1.4 wall / 1.5 wall, walls at least 0.5 s: median **1.00×** over 521 cases. Five cases were more than 25% slower than 1.4.0; they are listed in `REPORT-EXTRA.md`.

Suite B: Node 24/56, 1.4.0 54/56, 1.5.0 56/56. The 1.4.0 miss is `es861/384m` dump `fat` (node down). No `NO_BOOT`.

Suite C, same 2M index, 4 GB heap. Unsliced Node scroll 38.24 s, PIT 39.09 s. Scroll `--slices 2` versus unsliced Node: 3.60× (1.4.0) and 3.73× (1.5.0). PIT `--slices 16` versus unsliced Node: 15.01× (1.4.0) and 15.39× (1.5.0).

Historical context only, different campaign: November `relcmp-20261117` Suite A medians versus Node were 1.89× / 2.04× / 2.01× for 1.0.0 / 1.1.0 / 1.2.0. Those numbers are not columns in these tables.

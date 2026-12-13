# searchdump sequential speed suite — es710-plain (7.10.2)

**Results:** 35 PASS, 0 FAIL, 4 skipped/not-run, 35 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-11T22:58:35-05:00, finished 2026-12-11T23:22:39-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × es710-plain (7.10.2)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.337 | — | — | 74813 | 91.6 | — | PASS (NO_BASELINE) |
| restore-none | 9.233 | — | — | 10831 | 103.1 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.388 | — | — | 72049 | 105.8 | — | PASS (NO_BASELINE) |
| restore-gzip | 8.853 | — | — | 11296 | 111.2 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.419 | — | — | 70488 | 110.6 | — | PASS (NO_BASELINE) |
| restore-zstd | 8.777 | — | — | 11393 | 108.2 | — | PASS (NO_BASELINE) |
| copy | 9.340 | — | — | 10707 | 153.4 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.277 | — | — | 78324 | 107.4 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s2 | 1.266 | — | — | 78999 | 95.9 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s4 | 1.228 | — | — | 81435 | 84.9 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s8 | 1.301 | — | — | 76851 | 86.8 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-split-none | 1.082 | — | — | 92410 | 121.4 | — | PASS (NO_BASELINE) |
| restore-split-none | 9.695 | — | — | 10315 | 100.8 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.359 | — | — | 73592 | 114.0 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 9.444 | — | — | 10589 | 101.3 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.260 | — | — | 79379 | 142.7 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 9.749 | — | — | 10257 | 106.1 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.024 † | — | — | 42 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.067 † | — | — | 15 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.025 † | — | — | 40 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.192 † | — | — | 5 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 8.438 | — | — | 11852 | 102.1 | — | PASS (NO_BASELINE) |
| copy-norefresh | 8.958 | — | — | 11163 | 149.2 | — | PASS (NO_BASELINE) |
| dump-small | 0.636 | — | — | 157228 | 73.4 | — | PASS (NO_BASELINE) |
| restore-small | 5.938 | — | — | 16842 | 81.7 | — | PASS (NO_BASELINE) |
| dump-big | 1.007 | — | — | 33 | 282.0 | — | PASS (NO_BASELINE) |
| restore-big | 4.934 | — | — | 7 | 435.3 | — | PASS (NO_BASELINE) |
| dump-edge | 3.260 | — | — | 2893 | 299.4 | — | PASS (NO_BASELINE) |
| restore-edge | 3.153 | — | — | 2991 | 513.2 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 2.093 | — | — | 47778 | 79.6 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 21.391 | — | — | 4675 | 73.9 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.595 | — | — | 168025 | 74.0 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 7.111 | — | — | 14063 | 75.6 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.325 † | — | — | 307579 | 71.6 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 4.924 | — | — | 20307 | 79.5 | — | PASS (NO_BASELINE) |


# searchdump sequential speed suite — elasticsearch-plain (9.1.2)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T09:26:21-05:00, finished 2026-12-12T09:50:01-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × elasticsearch-plain (9.1.2)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.015 | — | — | 49626 | 91.9 | — | PASS (NO_BASELINE) |
| restore-none | 10.055 | — | — | 9945 | 114.3 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.859 | — | — | 53781 | 102.0 | — | PASS (NO_BASELINE) |
| restore-gzip | 10.418 | — | — | 9599 | 118.8 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.059 | — | — | 48562 | 105.1 | — | PASS (NO_BASELINE) |
| restore-zstd | 10.586 | — | — | 9446 | 129.7 | — | PASS (NO_BASELINE) |
| copy | 10.767 | — | — | 9288 | 160.3 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.997 | — | — | 50082 | 85.0 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.273 | — | — | 44001 | 90.9 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 1.862 | — | — | 53710 | 125.1 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.211 | — | — | 82564 | 151.1 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.060 | — | — | 94342 | 155.4 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.636 | — | — | 157179 | 205.7 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.594 | — | — | 168315 | 196.8 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.402 † | — | — | 249050 | 279.8 | — | PASS (NO_BASELINE) |
| dump-split-none | 1.992 | — | — | 50205 | 98.0 | — | PASS (NO_BASELINE) |
| restore-split-none | 10.598 | — | — | 9435 | 103.8 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.924 | — | — | 51964 | 113.1 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 10.561 | — | — | 9469 | 100.9 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.004 | — | — | 49901 | 120.0 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 10.434 | — | — | 9584 | 99.7 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.025 † | — | — | 39 | 26.9 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.073 † | — | — | 14 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.025 † | — | — | 40 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.242 † | — | — | 4 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 9.940 | — | — | 10061 | 120.7 | — | PASS (NO_BASELINE) |
| copy-norefresh | 10.533 | — | — | 9494 | 154.8 | — | PASS (NO_BASELINE) |
| dump-small | 1.085 | — | — | 92165 | 71.4 | — | PASS (NO_BASELINE) |
| restore-small | 5.663 | — | — | 17659 | 97.4 | — | PASS (NO_BASELINE) |
| dump-big | 0.895 | — | — | 37 | 333.8 | — | PASS (NO_BASELINE) |
| restore-big | 3.542 | — | — | 9 | 448.9 | — | PASS (NO_BASELINE) |
| dump-edge | 2.216 | — | — | 4255 | 331.9 | — | PASS (NO_BASELINE) |
| restore-edge | 2.756 | — | — | 3422 | 505.2 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 1.980 | — | — | 50502 | 77.3 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 26.254 | — | — | 3809 | 77.9 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.562 | — | — | 178090 | 76.3 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 9.291 | — | — | 10763 | 77.2 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.324 † | — | — | 309083 | 77.3 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 7.498 | — | — | 13337 | 76.9 | — | PASS (NO_BASELINE) |


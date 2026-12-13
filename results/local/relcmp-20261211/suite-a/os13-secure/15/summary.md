# searchdump sequential speed suite — os13-secure (1.3.20)

**Results:** 35 PASS, 0 FAIL, 4 skipped/not-run, 35 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T13:15:56-05:00, finished 2026-12-12T13:44:07-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × os13-secure (1.3.20)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.339 | — | — | 42754 | 82.1 | — | PASS (NO_BASELINE) |
| restore-none | 13.061 | — | — | 7656 | 105.8 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.779 | — | — | 56217 | 89.8 | — | PASS (NO_BASELINE) |
| restore-gzip | 12.368 | — | — | 8085 | 103.5 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.142 | — | — | 46687 | 80.8 | — | PASS (NO_BASELINE) |
| restore-zstd | 12.208 | — | — | 8191 | 103.5 | — | PASS (NO_BASELINE) |
| copy | 12.742 | — | — | 7848 | 139.9 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 2.028 | — | — | 49322 | 69.9 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s2 | 2.870 | — | — | 34840 | 102.7 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s4 | 1.680 | — | — | 59539 | 149.8 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s8 | 1.720 | — | — | 58152 | 181.3 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-split-none | 1.996 | — | — | 50088 | 76.8 | — | PASS (NO_BASELINE) |
| restore-split-none | 12.395 | — | — | 8068 | 101.9 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.083 | — | — | 48002 | 89.9 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 12.560 | — | — | 7962 | 108.1 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.108 | — | — | 47449 | 103.3 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 12.310 | — | — | 8123 | 109.3 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.026 † | — | — | 38 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.088 † | — | — | 11 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.026 † | — | — | 39 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.229 † | — | — | 4 | 27.1 | — | PASS (NO_BASELINE) |
| restore-norefresh | 11.577 | — | — | 8638 | 99.7 | — | PASS (NO_BASELINE) |
| copy-norefresh | 11.575 | — | — | 8640 | 136.4 | — | PASS (NO_BASELINE) |
| dump-small | 1.172 | — | — | 85331 | 56.5 | — | PASS (NO_BASELINE) |
| restore-small | 6.588 | — | — | 15180 | 82.3 | — | PASS (NO_BASELINE) |
| dump-big | 2.131 | — | — | 16 | 289.0 | — | PASS (NO_BASELINE) |
| restore-big | 5.974 | — | — | 6 | 439.0 | — | PASS (NO_BASELINE) |
| dump-edge | 4.216 | — | — | 2237 | 306.4 | — | PASS (NO_BASELINE) |
| restore-edge | 5.041 | — | — | 1871 | 556.0 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 2.990 | — | — | 33441 | 81.0 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 23.675 | — | — | 4224 | 82.0 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.782 | — | — | 127876 | 78.7 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 8.701 | — | — | 11493 | 80.3 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.439 † | — | — | 227953 | 78.1 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 5.821 | — | — | 17180 | 79.4 | — | PASS (NO_BASELINE) |


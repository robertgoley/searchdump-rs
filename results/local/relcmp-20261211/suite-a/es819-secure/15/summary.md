# searchdump sequential speed suite — es819-secure (8.19.23)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T08:10:18-05:00, finished 2026-12-12T08:37:36-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × es819-secure (8.19.23)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.199 | — | — | 45465 | 83.7 | — | PASS (NO_BASELINE) |
| restore-none | 10.788 | — | — | 9270 | 111.2 | — | PASS (NO_BASELINE) |
| dump-gzip | 2.265 | — | — | 44157 | 90.8 | — | PASS (NO_BASELINE) |
| restore-gzip | 10.448 | — | — | 9571 | 122.1 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.227 | — | — | 44904 | 95.0 | — | PASS (NO_BASELINE) |
| restore-zstd | 10.544 | — | — | 9484 | 111.8 | — | PASS (NO_BASELINE) |
| copy | 11.076 | — | — | 9028 | 141.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 2.214 | — | — | 45158 | 81.9 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.610 | — | — | 38315 | 82.2 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 2.017 | — | — | 49573 | 102.6 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.384 | — | — | 72256 | 113.9 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.123 | — | — | 89023 | 146.1 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.749 | — | — | 133558 | 163.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.660 | — | — | 151590 | 196.9 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.422 † | — | — | 237016 | 238.8 | — | PASS (NO_BASELINE) |
| dump-split-none | 2.271 | — | — | 44038 | 82.2 | — | PASS (NO_BASELINE) |
| restore-split-none | 10.901 | — | — | 9173 | 102.0 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.275 | — | — | 43951 | 118.9 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 10.767 | — | — | 9288 | 108.3 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.151 | — | — | 46498 | 103.5 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 10.393 | — | — | 9622 | 104.7 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.026 † | — | — | 38 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.120 † | — | — | 8 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.027 † | — | — | 38 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.381 † | — | — | 3 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 9.939 | — | — | 10061 | 107.5 | — | PASS (NO_BASELINE) |
| copy-norefresh | 10.489 | — | — | 9534 | 152.6 | — | PASS (NO_BASELINE) |
| dump-small | 1.168 | — | — | 85649 | 73.8 | — | PASS (NO_BASELINE) |
| restore-small | 6.617 | — | — | 15112 | 91.5 | — | PASS (NO_BASELINE) |
| dump-big | 1.111 | — | — | 30 | 294.2 | — | PASS (NO_BASELINE) |
| restore-big | 3.388 | — | — | 10 | 451.4 | — | PASS (NO_BASELINE) |
| dump-edge | 2.528 | — | — | 3731 | 345.5 | — | PASS (NO_BASELINE) |
| restore-edge | 2.849 | — | — | 3310 | 510.2 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 2.461 | — | — | 40634 | 80.7 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 27.928 | — | — | 3581 | 83.3 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.639 | — | — | 156489 | 79.3 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 10.282 | — | — | 9725 | 83.3 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.360 † | — | — | 277827 | 76.3 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 7.900 | — | — | 12658 | 81.9 | — | PASS (NO_BASELINE) |


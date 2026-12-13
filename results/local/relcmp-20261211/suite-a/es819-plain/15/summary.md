# searchdump sequential speed suite — es819-plain (8.19.23)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T06:53:43-05:00, finished 2026-12-12T07:17:09-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × es819-plain (8.19.23)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.916 | — | — | 52197 | 93.4 | — | PASS (NO_BASELINE) |
| restore-none | 10.313 | — | — | 9696 | 113.8 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.798 | — | — | 55632 | 103.3 | — | PASS (NO_BASELINE) |
| restore-gzip | 10.120 | — | — | 9881 | 115.3 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.653 | — | — | 60502 | 103.5 | — | PASS (NO_BASELINE) |
| restore-zstd | 10.318 | — | — | 9692 | 122.0 | — | PASS (NO_BASELINE) |
| copy | 10.731 | — | — | 9319 | 153.2 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.892 | — | — | 52861 | 93.7 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.240 | — | — | 44649 | 93.8 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 1.879 | — | — | 53211 | 130.4 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.210 | — | — | 82635 | 147.4 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.017 | — | — | 98282 | 163.3 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.650 | — | — | 153901 | 193.8 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.623 | — | — | 160624 | 218.5 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.366 † | — | — | 273126 | 283.7 | — | PASS (NO_BASELINE) |
| dump-split-none | 1.919 | — | — | 52100 | 97.8 | — | PASS (NO_BASELINE) |
| restore-split-none | 10.405 | — | — | 9611 | 103.4 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.895 | — | — | 52770 | 119.6 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 10.429 | — | — | 9588 | 101.3 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.931 | — | — | 51778 | 124.7 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 10.424 | — | — | 9593 | 103.2 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.024 † | — | — | 41 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.074 † | — | — | 14 | 26.9 | — | PASS (NO_BASELINE) |
| settings-dump | 0.025 † | — | — | 40 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.252 † | — | — | 4 | 27.1 | — | PASS (NO_BASELINE) |
| restore-norefresh | 9.629 | — | — | 10386 | 114.0 | — | PASS (NO_BASELINE) |
| copy-norefresh | 10.370 | — | — | 9643 | 161.5 | — | PASS (NO_BASELINE) |
| dump-small | 1.018 | — | — | 98270 | 72.2 | — | PASS (NO_BASELINE) |
| restore-small | 6.607 | — | — | 15135 | 87.8 | — | PASS (NO_BASELINE) |
| dump-big | 0.877 | — | — | 38 | 348.3 | — | PASS (NO_BASELINE) |
| restore-big | 3.275 | — | — | 10 | 449.1 | — | PASS (NO_BASELINE) |
| dump-edge | 2.206 | — | — | 4275 | 334.4 | — | PASS (NO_BASELINE) |
| restore-edge | 2.512 | — | — | 3754 | 589.3 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 1.995 | — | — | 50127 | 75.7 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 25.596 | — | — | 3907 | 79.6 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.558 | — | — | 179141 | 78.8 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 8.839 | — | — | 11313 | 78.0 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.322 † | — | — | 310631 | 76.8 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 7.327 | — | — | 13649 | 78.1 | — | PASS (NO_BASELINE) |


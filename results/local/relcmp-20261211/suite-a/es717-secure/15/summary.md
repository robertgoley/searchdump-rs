# searchdump sequential speed suite — es717-secure (7.17.29)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T03:11:17-05:00, finished 2026-12-12T03:39:59-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × es717-secure (7.17.29)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.168 | — | — | 46122 | 73.9 | — | PASS (NO_BASELINE) |
| restore-none | 10.757 | — | — | 9296 | 100.0 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.581 | — | — | 63270 | 88.8 | — | PASS (NO_BASELINE) |
| restore-gzip | 10.650 | — | — | 9390 | 104.7 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.134 | — | — | 46854 | 91.8 | — | PASS (NO_BASELINE) |
| restore-zstd | 10.985 | — | — | 9103 | 103.9 | — | PASS (NO_BASELINE) |
| copy | 11.591 | — | — | 8627 | 136.6 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 2.099 | — | — | 47633 | 78.0 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.314 | — | — | 43223 | 72.8 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 2.793 | — | — | 35802 | 102.3 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.120 | — | — | 89257 | 117.9 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.666 | — | — | 60033 | 145.9 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.656 | — | — | 152473 | 175.9 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 4.018 | — | — | 24891 | 157.4 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.424 † | — | — | 236097 | 267.0 | — | PASS (NO_BASELINE) |
| dump-split-none | 2.007 | — | — | 49833 | 82.1 | — | PASS (NO_BASELINE) |
| restore-split-none | 12.297 | — | — | 8132 | 104.2 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.903 | — | — | 52553 | 118.1 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 12.031 | — | — | 8312 | 106.6 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.845 | — | — | 54214 | 117.1 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 11.897 | — | — | 8406 | 103.2 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.026 † | — | — | 39 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.073 † | — | — | 14 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.025 † | — | — | 40 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.192 † | — | — | 5 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 10.376 | — | — | 9638 | 98.3 | — | PASS (NO_BASELINE) |
| copy-norefresh | 11.169 | — | — | 8954 | 145.2 | — | PASS (NO_BASELINE) |
| dump-small | 1.109 | — | — | 90195 | 58.7 | — | PASS (NO_BASELINE) |
| restore-small | 6.414 | — | — | 15590 | 94.4 | — | PASS (NO_BASELINE) |
| dump-big | 1.839 | — | — | 18 | 244.2 | — | PASS (NO_BASELINE) |
| restore-big | 5.564 | — | — | 6 | 440.5 | — | PASS (NO_BASELINE) |
| dump-edge | 3.502 | — | — | 2693 | 303.4 | — | PASS (NO_BASELINE) |
| restore-edge | 4.410 | — | — | 2138 | 567.5 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 2.816 | — | — | 35514 | 82.7 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 26.341 | — | — | 3796 | 81.0 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.682 | — | — | 146701 | 79.9 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 10.178 | — | — | 9825 | 79.6 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.388 † | — | — | 257493 | 78.3 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 7.052 | — | — | 14181 | 81.0 | — | PASS (NO_BASELINE) |


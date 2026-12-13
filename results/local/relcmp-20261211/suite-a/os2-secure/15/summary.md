# searchdump sequential speed suite — os2-secure (2.19.7)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T15:54:40-05:00, finished 2026-12-12T16:23:34-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × os2-secure (2.19.7)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.541 | — | — | 39359 | 73.9 | — | PASS (NO_BASELINE) |
| restore-none | 13.580 | — | — | 7364 | 97.5 | — | PASS (NO_BASELINE) |
| dump-gzip | 2.176 | — | — | 45956 | 94.7 | — | PASS (NO_BASELINE) |
| restore-gzip | 13.079 | — | — | 7646 | 104.4 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.244 | — | — | 44571 | 89.8 | — | PASS (NO_BASELINE) |
| restore-zstd | 12.931 | — | — | 7734 | 98.9 | — | PASS (NO_BASELINE) |
| copy | 12.959 | — | — | 7716 | 133.8 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 2.133 | — | — | 46890 | 69.8 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.411 | — | — | 41483 | 74.2 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 2.277 | — | — | 43921 | 100.4 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 2.960 | — | — | 33784 | 103.6 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.211 | — | — | 82562 | 140.9 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 1.518 | — | — | 65861 | 147.8 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.809 | — | — | 123628 | 183.6 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 1.013 | — | — | 98669 | 221.4 | — | PASS (NO_BASELINE) |
| dump-split-none | 2.279 | — | — | 43888 | 76.0 | — | PASS (NO_BASELINE) |
| restore-split-none | 13.399 | — | — | 7463 | 97.9 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.151 | — | — | 46498 | 103.6 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 13.153 | — | — | 7603 | 99.7 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.102 | — | — | 47572 | 95.0 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 13.350 | — | — | 7490 | 100.8 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.027 † | — | — | 37 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.108 † | — | — | 9 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.027 † | — | — | 37 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.263 † | — | — | 4 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 12.600 | — | — | 7937 | 104.1 | — | PASS (NO_BASELINE) |
| copy-norefresh | 12.326 | — | — | 8113 | 136.8 | — | PASS (NO_BASELINE) |
| dump-small | 1.242 | — | — | 80502 | 54.8 | — | PASS (NO_BASELINE) |
| restore-small | 7.207 | — | — | 13874 | 84.4 | — | PASS (NO_BASELINE) |
| dump-big | 1.765 | — | — | 19 | 242.2 | — | PASS (NO_BASELINE) |
| restore-big | 3.625 | — | — | 9 | 453.8 | — | PASS (NO_BASELINE) |
| dump-edge | 3.439 | — | — | 2742 | 323.3 | — | PASS (NO_BASELINE) |
| restore-edge | 7.449 | — | — | 1266 | 547.3 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 2.725 | — | — | 36701 | 76.8 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 22.857 | — | — | 4375 | 79.7 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.705 | — | — | 141848 | 76.5 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 7.881 | — | — | 12689 | 79.4 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.372 † | — | — | 269169 | 76.2 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 5.431 | — | — | 18413 | 81.7 | — | PASS (NO_BASELINE) |


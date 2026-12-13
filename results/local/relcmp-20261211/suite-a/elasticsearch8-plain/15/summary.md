# searchdump sequential speed suite — elasticsearch8-plain (8.6.1)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T04:25:39-05:00, finished 2026-12-12T04:48:27-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × elasticsearch8-plain (8.6.1)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.899 | — | — | 52657 | 103.0 | — | PASS (NO_BASELINE) |
| restore-none | 9.012 | — | — | 11097 | 101.8 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.851 | — | — | 54038 | 108.1 | — | PASS (NO_BASELINE) |
| restore-gzip | 8.860 | — | — | 11286 | 110.7 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.868 | — | — | 53536 | 106.6 | — | PASS (NO_BASELINE) |
| restore-zstd | 8.953 | — | — | 11170 | 102.5 | — | PASS (NO_BASELINE) |
| copy | 9.407 | — | — | 10630 | 147.0 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.796 | — | — | 55674 | 87.8 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.137 | — | — | 46797 | 95.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 1.822 | — | — | 54893 | 118.4 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.142 | — | — | 87535 | 143.9 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.022 | — | — | 97890 | 183.8 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.628 | — | — | 159202 | 208.3 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.605 | — | — | 165156 | 226.8 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.388 † | — | — | 257919 | 265.3 | — | PASS (NO_BASELINE) |
| dump-split-none | 1.828 | — | — | 54712 | 92.9 | — | PASS (NO_BASELINE) |
| restore-split-none | 9.779 | — | — | 10226 | 97.8 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.804 | — | — | 55432 | 120.2 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 9.676 | — | — | 10335 | 98.9 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.747 | — | — | 57227 | 132.7 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 9.657 | — | — | 10355 | 98.0 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.025 † | — | — | 41 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.072 † | — | — | 14 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.025 † | — | — | 40 | 27.1 | — | PASS (NO_BASELINE) |
| settings-restore | 0.233 † | — | — | 4 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 8.572 | — | — | 11665 | 104.8 | — | PASS (NO_BASELINE) |
| copy-norefresh | 9.085 | — | — | 11007 | 159.5 | — | PASS (NO_BASELINE) |
| dump-small | 0.895 | — | — | 111768 | 76.3 | — | PASS (NO_BASELINE) |
| restore-small | 5.877 | — | — | 17017 | 85.8 | — | PASS (NO_BASELINE) |
| dump-big | 0.898 | — | — | 37 | 293.9 | — | PASS (NO_BASELINE) |
| restore-big | 3.420 | — | — | 10 | 448.9 | — | PASS (NO_BASELINE) |
| dump-edge | 2.547 | — | — | 3702 | 312.8 | — | PASS (NO_BASELINE) |
| restore-edge | 2.678 | — | — | 3521 | 593.3 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 2.039 | — | — | 49038 | 73.8 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 26.448 | — | — | 3781 | 77.0 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.563 | — | — | 177585 | 75.4 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 9.245 | — | — | 10816 | 79.3 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.354 † | — | — | 282238 | 75.3 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 7.290 | — | — | 13718 | 78.3 | — | PASS (NO_BASELINE) |


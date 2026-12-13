# searchdump sequential speed suite — es717-plain (7.17.29)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T01:54:34-05:00, finished 2026-12-12T02:18:34-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × es717-plain (7.17.29)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.911 | — | — | 52324 | 91.1 | — | PASS (NO_BASELINE) |
| restore-none | 9.952 | — | — | 10049 | 106.2 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.715 | — | — | 58302 | 107.3 | — | PASS (NO_BASELINE) |
| restore-gzip | 10.223 | — | — | 9782 | 108.9 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.866 | — | — | 53576 | 104.1 | — | PASS (NO_BASELINE) |
| restore-zstd | 9.962 | — | — | 10038 | 118.0 | — | PASS (NO_BASELINE) |
| copy | 10.451 | — | — | 9569 | 148.7 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.888 | — | — | 52961 | 93.6 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.070 | — | — | 48311 | 91.7 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 1.878 | — | — | 53246 | 125.4 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.115 | — | — | 89724 | 154.0 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.038 | — | — | 96348 | 160.1 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.624 | — | — | 160324 | 193.7 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.666 | — | — | 150232 | 230.0 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.365 † | — | — | 274268 | 275.8 | — | PASS (NO_BASELINE) |
| dump-split-none | 1.858 | — | — | 53826 | 99.4 | — | PASS (NO_BASELINE) |
| restore-split-none | 11.211 | — | — | 8920 | 99.0 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.711 | — | — | 58442 | 129.9 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 11.274 | — | — | 8870 | 103.1 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.592 | — | — | 62805 | 118.2 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 11.352 | — | — | 8809 | 103.9 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.025 † | — | — | 39 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.070 † | — | — | 14 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.023 † | — | — | 43 | 26.9 | — | PASS (NO_BASELINE) |
| settings-restore | 0.189 † | — | — | 5 | 26.9 | — | PASS (NO_BASELINE) |
| restore-norefresh | 9.850 | — | — | 10152 | 108.2 | — | PASS (NO_BASELINE) |
| copy-norefresh | 10.449 | — | — | 9570 | 145.6 | — | PASS (NO_BASELINE) |
| dump-small | 0.958 | — | — | 104423 | 71.5 | — | PASS (NO_BASELINE) |
| restore-small | 6.391 | — | — | 15648 | 93.1 | — | PASS (NO_BASELINE) |
| dump-big | 0.990 | — | — | 33 | 317.5 | — | PASS (NO_BASELINE) |
| restore-big | 5.395 | — | — | 6 | 435.2 | — | PASS (NO_BASELINE) |
| dump-edge | 2.420 | — | — | 3898 | 341.6 | — | PASS (NO_BASELINE) |
| restore-edge | 4.107 | — | — | 2296 | 576.3 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 2.152 | — | — | 46462 | 75.8 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 24.849 | — | — | 4024 | 75.8 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.579 | — | — | 172581 | 73.8 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 10.019 | — | — | 9981 | 81.6 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.323 † | — | — | 309690 | 73.9 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 6.882 | — | — | 14531 | 78.7 | — | PASS (NO_BASELINE) |


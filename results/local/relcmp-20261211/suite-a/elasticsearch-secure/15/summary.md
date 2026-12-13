# searchdump sequential speed suite — elasticsearch-secure (9.1.2)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T10:44:16-05:00, finished 2026-12-12T11:12:28-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × elasticsearch-secure (9.1.2)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.302 | — | — | 43442 | 76.8 | — | PASS (NO_BASELINE) |
| restore-none | 11.111 | — | — | 9000 | 107.7 | — | PASS (NO_BASELINE) |
| dump-gzip | 2.315 | — | — | 43189 | 92.8 | — | PASS (NO_BASELINE) |
| restore-gzip | 11.500 | — | — | 8696 | 106.9 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.352 | — | — | 42526 | 101.2 | — | PASS (NO_BASELINE) |
| restore-zstd | 11.285 | — | — | 8862 | 108.4 | — | PASS (NO_BASELINE) |
| copy | 11.910 | — | — | 8396 | 147.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 2.321 | — | — | 43082 | 87.5 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.660 | — | — | 37598 | 74.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 2.077 | — | — | 48149 | 104.5 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.353 | — | — | 73898 | 120.0 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.182 | — | — | 84605 | 145.1 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.740 | — | — | 135111 | 169.9 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.672 | — | — | 148844 | 220.2 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.454 † | — | — | 220372 | 265.1 | — | PASS (NO_BASELINE) |
| dump-split-none | 2.312 | — | — | 43248 | 81.6 | — | PASS (NO_BASELINE) |
| restore-split-none | 11.804 | — | — | 8472 | 104.0 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.281 | — | — | 43833 | 109.8 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 11.847 | — | — | 8441 | 105.7 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.290 | — | — | 43674 | 107.4 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 11.721 | — | — | 8532 | 108.4 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.026 † | — | — | 38 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.120 † | — | — | 8 | 27.1 | — | PASS (NO_BASELINE) |
| settings-dump | 0.025 † | — | — | 40 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.386 † | — | — | 3 | 27.1 | — | PASS (NO_BASELINE) |
| restore-norefresh | 10.947 | — | — | 9134 | 110.2 | — | PASS (NO_BASELINE) |
| copy-norefresh | 11.717 | — | — | 8535 | 146.2 | — | PASS (NO_BASELINE) |
| dump-small | 1.237 | — | — | 80834 | 65.9 | — | PASS (NO_BASELINE) |
| restore-small | 5.684 | — | — | 17593 | 94.3 | — | PASS (NO_BASELINE) |
| dump-big | 1.075 | — | — | 31 | 320.0 | — | PASS (NO_BASELINE) |
| restore-big | 3.762 | — | — | 9 | 438.5 | — | PASS (NO_BASELINE) |
| dump-edge | 2.496 | — | — | 3778 | 330.1 | — | PASS (NO_BASELINE) |
| restore-edge | 3.234 | — | — | 2916 | 511.1 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 2.448 | — | — | 40846 | 82.4 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 30.028 | — | — | 3330 | 81.2 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.635 | — | — | 157531 | 82.2 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 10.650 | — | — | 9389 | 81.1 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.376 † | — | — | 265978 | 77.5 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 8.642 | — | — | 11571 | 81.6 | — | PASS (NO_BASELINE) |


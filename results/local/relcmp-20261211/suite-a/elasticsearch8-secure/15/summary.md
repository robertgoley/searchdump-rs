# searchdump sequential speed suite — elasticsearch8-secure (8.6.1)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T05:39:18-05:00, finished 2026-12-12T06:05:27-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × elasticsearch8-secure (8.6.1)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.298 | — | — | 43514 | 95.9 | — | PASS (NO_BASELINE) |
| restore-none | 9.821 | — | — | 10182 | 104.4 | — | PASS (NO_BASELINE) |
| dump-gzip | 2.169 | — | — | 46105 | 94.4 | — | PASS (NO_BASELINE) |
| restore-gzip | 9.629 | — | — | 10385 | 108.9 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.260 | — | — | 44245 | 86.4 | — | PASS (NO_BASELINE) |
| restore-zstd | 9.766 | — | — | 10240 | 112.4 | — | PASS (NO_BASELINE) |
| copy | 10.131 | — | — | 9871 | 141.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 2.257 | — | — | 44312 | 92.8 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.712 | — | — | 36879 | 72.2 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 2.024 | — | — | 49398 | 103.0 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.340 | — | — | 74636 | 112.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.105 | — | — | 90532 | 154.1 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.708 | — | — | 141148 | 178.6 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.646 | — | — | 154845 | 218.6 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.435 † | — | — | 229858 | 257.6 | — | PASS (NO_BASELINE) |
| dump-split-none | 2.188 | — | — | 45708 | 80.3 | — | PASS (NO_BASELINE) |
| restore-split-none | 10.201 | — | — | 9802 | 101.8 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.122 | — | — | 47118 | 84.4 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 10.104 | — | — | 9898 | 104.4 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.073 | — | — | 48239 | 98.5 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 10.267 | — | — | 9740 | 105.1 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.026 † | — | — | 38 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.076 † | — | — | 13 | 27.1 | — | PASS (NO_BASELINE) |
| settings-dump | 0.026 † | — | — | 38 | 27.1 | — | PASS (NO_BASELINE) |
| settings-restore | 0.236 † | — | — | 4 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 9.140 | — | — | 10941 | 105.5 | — | PASS (NO_BASELINE) |
| copy-norefresh | 9.631 | — | — | 10383 | 143.1 | — | PASS (NO_BASELINE) |
| dump-small | 1.153 | — | — | 86700 | 68.3 | — | PASS (NO_BASELINE) |
| restore-small | 5.754 | — | — | 17379 | 87.9 | — | PASS (NO_BASELINE) |
| dump-big | 1.189 | — | — | 28 | 316.6 | — | PASS (NO_BASELINE) |
| restore-big | 3.446 | — | — | 10 | 454.4 | — | PASS (NO_BASELINE) |
| dump-edge | 2.961 | — | — | 3186 | 343.2 | — | PASS (NO_BASELINE) |
| restore-edge | 3.118 | — | — | 3025 | 513.2 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 2.540 | — | — | 39371 | 80.7 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 27.071 | — | — | 3694 | 81.2 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.648 | — | — | 154245 | 76.4 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 9.569 | — | — | 10451 | 78.3 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.382 † | — | — | 261881 | 79.5 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 7.533 | — | — | 13276 | 80.9 | — | PASS (NO_BASELINE) |


# searchdump sequential speed suite — es819-plain (8.19.23)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE; × faster median 2.04× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T06:05:28-05:00, finished 2026-12-12T06:53:42-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `042473432852…`
- searchdump-multi sha256 `91820ad176fa…`
- Node v22.22.1

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × es819-plain (8.19.23)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.003 | 3.844 | 1.92× | 49922 | 91.4 | — | PASS (NO_BASELINE) |
| restore-none | 10.141 | 17.438 | 1.72× | 9861 | 109.3 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.875 | 13.072 | 6.97× | 53347 | 103.4 | — | PASS (NO_BASELINE) |
| restore-gzip | 10.081 | 17.463 | 1.73× | 9920 | 107.9 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.838 | — | — | 54396 | 111.0 | — | PASS (NO_BASELINE) |
| restore-zstd | 9.826 | — | — | 10177 | 112.8 | — | PASS (NO_BASELINE) |
| copy | 10.639 | 18.291 | 1.72× | 9400 | 153.1 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.964 | — | — | 50927 | 88.4 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.309 | — | — | 43318 | 98.8 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 1.930 | — | — | 51815 | 102.8 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.234 | — | — | 81021 | 138.1 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.048 | — | — | 95390 | 150.2 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.687 | — | — | 145508 | 187.0 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.641 | — | — | 155982 | 188.0 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.405 † | — | — | 246877 | 259.0 | — | PASS (NO_BASELINE) |
| dump-split-none | 1.982 | 3.887 | 1.96× | 50456 | 106.9 | — | PASS (NO_BASELINE) |
| restore-split-none | 10.637 | 21.718 | 2.04× | 9401 | 102.1 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.965 | 4.995 | 2.54× | 50883 | 117.0 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 10.574 | 21.446 | 2.03× | 9458 | 105.9 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.994 | — | — | 50143 | 127.9 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 10.461 | — | — | 9559 | 103.5 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.024 † | 0.687 | 28.62× | 41 | 26.9 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.079 † | 0.799 | 10.11× | 13 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.024 † | 0.679 | 28.29× | 41 | 26.9 | — | PASS (NO_BASELINE) |
| settings-restore | 0.257 † | 0.921 | 3.58× | 4 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 10.226 | 13.696 | 1.34× | 9779 | 113.7 | — | PASS (NO_BASELINE) |
| copy-norefresh | 10.661 | 14.013 | 1.31× | 9380 | 146.7 | — | PASS (NO_BASELINE) |
| dump-small | 1.101 | 2.376 | 2.16× | 90866 | 67.4 | — | PASS (NO_BASELINE) |
| restore-small | 6.930 | 11.879 | 1.71× | 14430 | 84.1 | — | PASS (NO_BASELINE) |
| dump-big | 0.867 | 3.689 | 4.25× | 38 | 347.7 | — | PASS (NO_BASELINE) |
| restore-big | 3.254 | 7.069 | 2.17× | 10 | 448.1 | — | PASS (NO_BASELINE) |
| dump-edge | 2.086 | — | — | 4521 | 361.4 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 2.538 | — | — | 3716 | 507.4 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 2.031 | 15.106 | 7.44× | 49234 | 70.9 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 26.077 | 45.636 | 1.75× | 3835 | 79.1 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.567 | 4.389 | 7.74× | 176366 | 72.6 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 8.877 | 14.064 | 1.58× | 11265 | 79.8 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.326 † | 2.659 | 8.16× | 306411 | 80.0 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 7.170 | 8.858 | 1.24× | 13948 | 76.5 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1348708 (cap 1048576)


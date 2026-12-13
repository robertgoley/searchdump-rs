# searchdump sequential speed suite — elasticsearch8-secure (8.6.1)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE; × faster median 2.01× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T04:48:28-05:00, finished 2026-12-12T05:39:18-05:00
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

## searchdump × elasticsearch8-secure (8.6.1)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.327 | 4.304 | 1.85× | 42968 | 76.8 | — | PASS (NO_BASELINE) |
| restore-none | 9.762 | 16.257 | 1.67× | 10244 | 107.0 | — | PASS (NO_BASELINE) |
| dump-gzip | 2.120 | 13.114 | 6.19× | 47173 | 84.3 | — | PASS (NO_BASELINE) |
| restore-gzip | 9.743 | 16.016 | 1.64× | 10264 | 109.4 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.061 | — | — | 48519 | 95.5 | — | PASS (NO_BASELINE) |
| restore-zstd | 9.876 | — | — | 10125 | 101.6 | — | PASS (NO_BASELINE) |
| copy | 10.195 | 16.088 | 1.58× | 9809 | 139.8 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 2.151 | — | — | 46498 | 76.4 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.413 | — | — | 41446 | 72.6 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 2.089 | — | — | 47877 | 97.8 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.251 | — | — | 79966 | 112.9 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.130 | — | — | 88489 | 138.1 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.702 | — | — | 142378 | 167.0 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.688 | — | — | 145269 | 216.9 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.431 † | — | — | 231843 | 250.4 | — | PASS (NO_BASELINE) |
| dump-split-none | 2.048 | 4.125 | 2.01× | 48838 | 86.2 | — | PASS (NO_BASELINE) |
| restore-split-none | 10.331 | 19.725 | 1.91× | 9680 | 105.9 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.189 | 5.223 | 2.39× | 45678 | 100.1 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 10.266 | 19.965 | 1.94× | 9741 | 106.0 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.193 | — | — | 45594 | 104.9 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 10.380 | — | — | 9634 | 106.5 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.025 † | 0.693 | 27.72× | 40 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.070 † | 0.808 | 11.54× | 14 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.024 † | 0.698 | 29.08× | 42 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.223 † | 0.922 | 4.13× | 4 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 9.281 | 12.753 | 1.37× | 10775 | 108.8 | — | PASS (NO_BASELINE) |
| copy-norefresh | 9.978 | 13.055 | 1.31× | 10022 | 137.2 | — | PASS (NO_BASELINE) |
| dump-small | 1.068 | 2.396 | 2.24× | 93616 | 56.7 | — | PASS (NO_BASELINE) |
| restore-small | 5.958 | 10.745 | 1.80× | 16783 | 85.6 | — | PASS (NO_BASELINE) |
| dump-big | 1.127 | 4.148 | 3.68× | 29 | 290.5 | — | PASS (NO_BASELINE) |
| restore-big | 3.731 | 7.515 | 2.01× | 9 | 450.5 | — | PASS (NO_BASELINE) |
| dump-edge | 3.010 | — | — | 3133 | 327.2 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 3.174 | — | — | 2971 | 515.6 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 2.495 | 16.226 | 6.50× | 40075 | 76.2 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 27.179 | 47.046 | 1.73× | 3679 | 76.0 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.627 | 4.730 | 7.54× | 159505 | 78.8 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 9.284 | 14.705 | 1.58× | 10771 | 79.7 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.390 † | 2.817 | 7.22× | 256738 | 76.6 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 7.491 | 8.887 | 1.19× | 13349 | 79.3 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1211948 (cap 1048576)


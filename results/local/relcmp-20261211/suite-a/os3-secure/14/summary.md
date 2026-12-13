# searchdump sequential speed suite — os3-secure (3.9.0)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE; × faster median 2.01× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T17:42:20-05:00, finished 2026-12-12T18:41:09-05:00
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

## searchdump × os3-secure (3.9.0)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.933 | 3.962 | 2.05× | 51726 | 66.2 | — | PASS (NO_BASELINE) |
| restore-none | 16.019 | 24.614 | 1.54× | 6243 | 104.5 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.978 | 13.345 | 6.75× | 50550 | 88.3 | — | PASS (NO_BASELINE) |
| restore-gzip | 15.555 | 24.262 | 1.56× | 6429 | 94.6 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.014 | — | — | 49642 | 81.5 | — | PASS (NO_BASELINE) |
| restore-zstd | 14.176 | — | — | 7054 | 100.8 | — | PASS (NO_BASELINE) |
| copy | 15.649 | 24.357 | 1.56× | 6390 | 139.4 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.986 | — | — | 50342 | 68.5 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.464 | — | — | 40581 | 72.4 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 2.238 | — | — | 44693 | 110.8 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 2.854 | — | — | 35038 | 105.9 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.222 | — | — | 81849 | 160.4 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 1.462 | — | — | 68388 | 154.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.738 | — | — | 135563 | 183.2 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.961 | — | — | 104063 | 243.2 | — | PASS (NO_BASELINE) |
| dump-split-none | 2.047 | 3.916 | 1.91× | 48863 | 79.9 | — | PASS (NO_BASELINE) |
| restore-split-none | 14.015 | 27.374 | 1.95× | 7135 | 96.1 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.025 | 5.141 | 2.54× | 49379 | 106.8 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 15.645 | 28.279 | 1.81× | 6392 | 97.1 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.957 | — | — | 51092 | 103.4 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 12.994 | — | — | 7696 | 106.4 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.025 † | 0.705 | 28.20× | 40 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.105 † | 0.894 | 8.51× | 10 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.026 † | 0.700 | 26.92× | 38 | 26.7 | — | PASS (NO_BASELINE) |
| settings-restore | 0.260 † | 0.964 | 3.71× | 4 | 26.5 | — | PASS (NO_BASELINE) |
| restore-norefresh | 12.554 | 17.229 | 1.37× | 7966 | 104.4 | — | PASS (NO_BASELINE) |
| copy-norefresh | 12.857 | 15.311 | 1.19× | 7778 | 137.4 | — | PASS (NO_BASELINE) |
| dump-small | 1.195 | 2.403 | 2.01× | 83692 | 62.2 | — | PASS (NO_BASELINE) |
| restore-small | 8.174 | 15.015 | 1.84× | 12235 | 84.1 | — | PASS (NO_BASELINE) |
| dump-big | 1.537 | 4.431 | 2.88× | 22 | 244.8 | — | PASS (NO_BASELINE) |
| restore-big | 4.116 | 7.812 | 1.90× | 8 | 438.0 | — | PASS (NO_BASELINE) |
| dump-edge | 3.433 | — | — | 2748 | 311.2 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 3.138 | — | — | 3005 | 507.2 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 2.601 | 16.071 | 6.18× | 38454 | 76.1 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 23.310 | 44.083 | 1.89× | 4290 | 82.2 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.663 | 4.802 | 7.24× | 150902 | 76.2 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 7.921 | 23.354 | 2.95× | 12625 | 77.3 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.619 | 2.793 | 4.51× | 161547 | 76.4 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 5.076 | 8.322 | 1.64× | 19702 | 83.2 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1213016 (cap 1048576)


# searchdump sequential speed suite — os2-secure (2.19.7)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE; × faster median 1.98× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T14:57:31-05:00, finished 2026-12-12T15:54:39-05:00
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

## searchdump × os2-secure (2.19.7)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.981 | 4.089 | 2.06× | 50487 | 72.6 | — | PASS (NO_BASELINE) |
| restore-none | 14.082 | 24.068 | 1.71× | 7101 | 90.8 | — | PASS (NO_BASELINE) |
| dump-gzip | 2.061 | 13.337 | 6.47× | 48521 | 88.3 | — | PASS (NO_BASELINE) |
| restore-gzip | 14.407 | 23.622 | 1.64× | 6941 | 96.0 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.250 | — | — | 44448 | 88.7 | — | PASS (NO_BASELINE) |
| restore-zstd | 13.333 | — | — | 7500 | 96.7 | — | PASS (NO_BASELINE) |
| copy | 14.900 | 22.301 | 1.50× | 6711 | 137.0 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 2.160 | — | — | 46294 | 68.3 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.515 | — | — | 39765 | 67.1 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 2.257 | — | — | 44312 | 98.6 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 2.820 | — | — | 35456 | 103.0 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.260 | — | — | 79391 | 130.8 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 1.633 | — | — | 61254 | 138.9 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.788 | — | — | 126828 | 196.6 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 1.054 | — | — | 94841 | 228.6 | — | PASS (NO_BASELINE) |
| dump-split-none | 2.288 | 4.132 | 1.81× | 43715 | 72.4 | — | PASS (NO_BASELINE) |
| restore-split-none | 14.627 | 26.594 | 1.82× | 6837 | 94.6 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.342 | 5.476 | 2.34× | 42697 | 92.6 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 14.439 | 25.814 | 1.79× | 6926 | 100.6 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.175 | — | — | 45979 | 105.7 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 13.861 | — | — | 7214 | 98.4 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.027 † | 0.714 | 26.44× | 37 | 26.4 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.112 † | 0.903 | 8.06× | 9 | 26.6 | — | PASS (NO_BASELINE) |
| settings-dump | 0.025 † | 0.711 | 28.44× | 40 | 26.6 | — | PASS (NO_BASELINE) |
| settings-restore | 0.266 † | 0.968 | 3.64× | 4 | 26.6 | — | PASS (NO_BASELINE) |
| restore-norefresh | 11.510 | 16.389 | 1.42× | 8688 | 96.2 | — | PASS (NO_BASELINE) |
| copy-norefresh | 12.036 | 16.013 | 1.33× | 8308 | 138.8 | — | PASS (NO_BASELINE) |
| dump-small | 1.183 | 2.637 | 2.23× | 84520 | 60.0 | — | PASS (NO_BASELINE) |
| restore-small | 8.122 | 13.363 | 1.65× | 12312 | 91.6 | — | PASS (NO_BASELINE) |
| dump-big | 1.735 | 4.761 | 2.74× | 19 | 303.7 | — | PASS (NO_BASELINE) |
| restore-big | 3.954 | 7.844 | 1.98× | 8 | 439.8 | — | PASS (NO_BASELINE) |
| dump-edge | 3.593 | — | — | 2625 | 322.8 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 6.283 | — | — | 1501 | 511.9 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 3.246 | 16.280 | 5.02× | 30808 | 79.9 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 22.975 | 43.623 | 1.90× | 4352 | 79.4 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.795 | 4.804 | 6.04× | 125775 | 78.1 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 7.925 | 13.241 | 1.67× | 12618 | 81.3 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.481 † | 2.822 | 5.87× | 208064 | 77.6 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 5.484 | 8.379 | 1.53× | 18236 | 79.7 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1215680 (cap 1048576)


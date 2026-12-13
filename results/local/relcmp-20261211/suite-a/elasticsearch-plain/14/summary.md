# searchdump sequential speed suite — elasticsearch-plain (9.1.2)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE; × faster median 2.04× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T08:37:38-05:00, finished 2026-12-12T09:26:20-05:00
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

## searchdump × elasticsearch-plain (9.1.2)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.061 | 4.069 | 1.97× | 48525 | 102.1 | — | PASS (NO_BASELINE) |
| restore-none | 10.482 | 18.044 | 1.72× | 9541 | 112.2 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.913 | 13.272 | 6.94× | 52263 | 100.7 | — | PASS (NO_BASELINE) |
| restore-gzip | 10.637 | 18.427 | 1.73× | 9401 | 112.7 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.066 | — | — | 48401 | 106.7 | — | PASS (NO_BASELINE) |
| restore-zstd | 10.243 | — | — | 9762 | 109.1 | — | PASS (NO_BASELINE) |
| copy | 11.088 | 18.732 | 1.69× | 9019 | 157.6 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.956 | — | — | 51130 | 88.7 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.262 | — | — | 44203 | 110.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 1.921 | — | — | 52066 | 107.7 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.186 | — | — | 84339 | 143.4 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.048 | — | — | 95388 | 144.1 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.669 | — | — | 149478 | 186.6 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.632 | — | — | 158251 | 194.7 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.412 † | — | — | 242505 | 268.7 | — | PASS (NO_BASELINE) |
| dump-split-none | 1.923 | 3.922 | 2.04× | 51999 | 116.7 | — | PASS (NO_BASELINE) |
| restore-split-none | 10.816 | 21.876 | 2.02× | 9245 | 106.8 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.922 | 4.930 | 2.57× | 52020 | 119.3 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 10.743 | 21.705 | 2.02× | 9309 | 98.3 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.001 | — | — | 49973 | 119.2 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 10.458 | — | — | 9562 | 98.6 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.025 † | 0.676 | 27.04× | 41 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.069 † | 0.803 | 11.64× | 14 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.024 † | 0.666 | 27.75× | 42 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.232 † | 0.906 | 3.91× | 4 | 26.9 | — | PASS (NO_BASELINE) |
| restore-norefresh | 9.975 | 14.312 | 1.43× | 10025 | 117.8 | — | PASS (NO_BASELINE) |
| copy-norefresh | 10.644 | 14.316 | 1.34× | 9395 | 147.1 | — | PASS (NO_BASELINE) |
| dump-small | 1.190 | 2.620 | 2.20× | 84037 | 66.4 | — | PASS (NO_BASELINE) |
| restore-small | 5.881 | 10.752 | 1.83× | 17005 | 92.4 | — | PASS (NO_BASELINE) |
| dump-big | 0.943 | 3.864 | 4.10× | 35 | 334.3 | — | PASS (NO_BASELINE) |
| restore-big | 3.538 | 7.479 | 2.11× | 9 | 448.6 | — | PASS (NO_BASELINE) |
| dump-edge | 2.371 | — | — | 3977 | 303.5 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 2.809 | — | — | 3357 | 589.2 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 2.521 | 15.051 | 5.97× | 39673 | 76.6 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 26.994 | 47.886 | 1.77× | 3704 | 75.5 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.654 | 4.501 | 6.88× | 153016 | 73.6 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 9.238 | 14.406 | 1.56× | 10825 | 75.4 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.365 † | 2.620 | 7.18× | 274201 | 75.3 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 5.783 | 8.783 | 1.52× | 17291 | 79.3 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1071224 (cap 1048576)


# searchdump sequential speed suite — es717-secure (7.17.29)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE; × faster median 1.82× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T02:18:36-05:00, finished 2026-12-12T03:11:16-05:00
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

## searchdump × es717-secure (7.17.29)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.384 | 4.297 | 1.80× | 41954 | 76.4 | — | PASS (NO_BASELINE) |
| restore-none | 10.385 | 17.355 | 1.67× | 9630 | 99.3 | — | PASS (NO_BASELINE) |
| dump-gzip | 2.046 | 13.322 | 6.51× | 48881 | 88.1 | — | PASS (NO_BASELINE) |
| restore-gzip | 10.479 | 17.507 | 1.67× | 9543 | 104.3 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.123 | — | — | 47093 | 85.5 | — | PASS (NO_BASELINE) |
| restore-zstd | 10.457 | — | — | 9563 | 112.4 | — | PASS (NO_BASELINE) |
| copy | 11.067 | 17.540 | 1.58× | 9036 | 134.1 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 2.143 | — | — | 46654 | 74.3 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.313 | — | — | 43234 | 70.2 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 2.097 | — | — | 47678 | 104.4 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.259 | — | — | 79420 | 118.2 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.187 | — | — | 84224 | 148.9 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.706 | — | — | 141632 | 171.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.714 | — | — | 140042 | 231.2 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.457 † | — | — | 218899 | 251.4 | — | PASS (NO_BASELINE) |
| dump-split-none | 2.293 | 4.145 | 1.81× | 43614 | 81.1 | — | PASS (NO_BASELINE) |
| restore-split-none | 12.183 | 22.116 | 1.82× | 8208 | 104.6 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.117 | 5.442 | 2.57× | 47245 | 104.3 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 12.178 | 22.119 | 1.82× | 8212 | 105.2 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.240 | — | — | 44638 | 98.2 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 12.025 | — | — | 8316 | 106.4 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.025 † | 0.692 | 27.68× | 40 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.069 † | 0.821 | 11.90× | 15 | 27.1 | — | PASS (NO_BASELINE) |
| settings-dump | 0.024 † | 0.706 | 29.42× | 42 | 27.1 | — | PASS (NO_BASELINE) |
| settings-restore | 0.182 † | 0.867 | 4.76× | 6 | 27.1 | — | PASS (NO_BASELINE) |
| restore-norefresh | 10.063 | 13.877 | 1.38× | 9937 | 105.7 | — | PASS (NO_BASELINE) |
| copy-norefresh | 10.841 | 13.991 | 1.29× | 9224 | 143.9 | — | PASS (NO_BASELINE) |
| dump-small | 1.108 | 2.373 | 2.14× | 90261 | 54.8 | — | PASS (NO_BASELINE) |
| restore-small | 6.253 | 10.924 | 1.75× | 15992 | 88.6 | — | PASS (NO_BASELINE) |
| dump-big | 1.628 | 4.421 | 2.72× | 20 | 268.6 | — | PASS (NO_BASELINE) |
| restore-big | 5.452 | 9.495 | 1.74× | 6 | 438.8 | — | PASS (NO_BASELINE) |
| dump-edge | 3.456 | — | — | 2729 | 335.2 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 4.402 | — | — | 2142 | 597.4 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 2.746 | 16.358 | 5.96× | 36416 | 82.1 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 25.979 | 46.530 | 1.79× | 3849 | 81.3 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.728 | 4.777 | 6.56× | 137417 | 77.7 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 10.204 | 15.433 | 1.51× | 9800 | 79.4 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.407 † | 2.889 | 7.10× | 245929 | 80.4 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 6.891 | 9.755 | 1.42× | 14512 | 78.6 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1356148 (cap 1048576)


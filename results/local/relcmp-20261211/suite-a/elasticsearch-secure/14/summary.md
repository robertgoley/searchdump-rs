# searchdump sequential speed suite — elasticsearch-secure (9.1.2)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE; × faster median 1.94× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T09:50:02-05:00, finished 2026-12-12T10:44:15-05:00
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

## searchdump × elasticsearch-secure (9.1.2)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.372 | 4.514 | 1.90× | 42160 | 76.4 | — | PASS (NO_BASELINE) |
| restore-none | 11.318 | 18.622 | 1.65× | 8835 | 111.8 | — | PASS (NO_BASELINE) |
| dump-gzip | 2.291 | 13.996 | 6.11× | 43657 | 90.2 | — | PASS (NO_BASELINE) |
| restore-gzip | 11.074 | 19.046 | 1.72× | 9030 | 111.1 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.180 | — | — | 45881 | 93.9 | — | PASS (NO_BASELINE) |
| restore-zstd | 10.905 | — | — | 9170 | 109.0 | — | PASS (NO_BASELINE) |
| copy | 11.687 | 19.095 | 1.63× | 8556 | 134.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 2.306 | — | — | 43370 | 84.3 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.461 | — | — | 40630 | 68.1 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 2.061 | — | — | 48509 | 109.2 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.385 | — | — | 72217 | 104.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.134 | — | — | 88154 | 132.4 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.741 | — | — | 134937 | 160.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.680 | — | — | 146985 | 195.2 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.449 † | — | — | 222770 | 237.6 | — | PASS (NO_BASELINE) |
| dump-split-none | 2.313 | 4.210 | 1.82× | 43231 | 80.9 | — | PASS (NO_BASELINE) |
| restore-split-none | 11.327 | 21.928 | 1.94× | 8828 | 107.8 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.196 | 5.279 | 2.40× | 45533 | 115.2 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 11.113 | 21.980 | 1.98× | 8999 | 102.6 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.344 | — | — | 42653 | 104.9 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 11.082 | — | — | 9024 | 110.6 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.026 † | 0.711 | 27.35× | 38 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.120 † | 0.912 | 7.60× | 8 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.025 † | 0.700 | 28.00× | 40 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.369 † | 1.068 | 2.89× | 3 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 10.568 | 14.268 | 1.35× | 9463 | 106.3 | — | PASS (NO_BASELINE) |
| copy-norefresh | 11.079 | 14.518 | 1.31× | 9026 | 142.8 | — | PASS (NO_BASELINE) |
| dump-small | 1.182 | 2.561 | 2.17× | 84595 | 73.9 | — | PASS (NO_BASELINE) |
| restore-small | 5.866 | 10.824 | 1.85× | 17049 | 99.8 | — | PASS (NO_BASELINE) |
| dump-big | 1.129 | 4.037 | 3.58× | 29 | 289.7 | — | PASS (NO_BASELINE) |
| restore-big | 3.943 | 7.601 | 1.93× | 8 | 440.0 | — | PASS (NO_BASELINE) |
| dump-edge | 2.642 | — | — | 3570 | 330.2 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 3.287 | — | — | 2869 | 506.1 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 2.534 | 16.170 | 6.38× | 39464 | 76.1 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 29.985 | 50.220 | 1.67× | 3335 | 81.3 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.653 | 4.820 | 7.38× | 153161 | 78.3 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 10.477 | 15.712 | 1.50× | 9544 | 80.0 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.381 † | 2.875 | 7.55× | 262609 | 74.4 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 8.757 | 9.509 | 1.09× | 11420 | 81.6 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1211680 (cap 1048576)


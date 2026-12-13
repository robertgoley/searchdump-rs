# searchdump sequential speed suite — es717-plain (7.17.29)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE; × faster median 1.93× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T01:05:41-05:00, finished 2026-12-12T01:54:33-05:00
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

## searchdump × es717-plain (7.17.29)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.984 | 3.833 | 1.93× | 50402 | 89.3 | — | PASS (NO_BASELINE) |
| restore-none | 10.026 | 16.348 | 1.63× | 9974 | 109.3 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.753 | 13.242 | 7.55× | 57039 | 117.0 | — | PASS (NO_BASELINE) |
| restore-gzip | 9.924 | 16.676 | 1.68× | 10076 | 103.7 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.427 | — | — | 70098 | 102.3 | — | PASS (NO_BASELINE) |
| restore-zstd | 9.933 | — | — | 10068 | 108.8 | — | PASS (NO_BASELINE) |
| copy | 10.685 | 16.529 | 1.55× | 9359 | 152.3 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.815 | — | — | 55086 | 89.0 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.114 | — | — | 47313 | 102.9 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 1.920 | — | — | 52082 | 123.9 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.128 | — | — | 88633 | 150.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.027 | — | — | 97344 | 176.9 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.648 | — | — | 154263 | 205.4 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.678 | — | — | 147519 | 200.7 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.410 † | — | — | 243914 | 276.5 | — | PASS (NO_BASELINE) |
| dump-split-none | 1.852 | 3.933 | 2.12× | 53999 | 117.1 | — | PASS (NO_BASELINE) |
| restore-split-none | 11.255 | 21.683 | 1.93× | 8885 | 103.4 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.720 | 5.137 | 2.99× | 58135 | 121.1 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 11.623 | 21.658 | 1.86× | 8604 | 97.6 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.866 | — | — | 53590 | 124.0 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 11.965 | — | — | 8358 | 107.8 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.025 † | 0.676 | 27.04× | 40 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.081 † | 0.801 | 9.89× | 12 | 26.9 | — | PASS (NO_BASELINE) |
| settings-dump | 0.026 † | 0.677 | 26.04× | 39 | 26.9 | — | PASS (NO_BASELINE) |
| settings-restore | 0.183 † | 0.854 | 4.67× | 6 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 9.658 | 13.056 | 1.35× | 10355 | 108.4 | — | PASS (NO_BASELINE) |
| copy-norefresh | 10.300 | 13.168 | 1.28× | 9709 | 152.5 | — | PASS (NO_BASELINE) |
| dump-small | 1.011 | 2.249 | 2.22× | 98882 | 76.8 | — | PASS (NO_BASELINE) |
| restore-small | 5.879 | 10.884 | 1.85× | 17009 | 85.0 | — | PASS (NO_BASELINE) |
| dump-big | 1.085 | 4.043 | 3.73× | 30 | 318.4 | — | PASS (NO_BASELINE) |
| restore-big | 5.491 | 8.905 | 1.62× | 6 | 435.1 | — | PASS (NO_BASELINE) |
| dump-edge | 2.604 | — | — | 3622 | 339.6 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 4.097 | — | — | 2302 | 520.6 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 2.655 | 15.373 | 5.79× | 37662 | 75.5 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 25.815 | 46.103 | 1.79× | 3874 | 74.3 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.685 | 4.483 | 6.54× | 145956 | 74.2 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 10.134 | 15.252 | 1.51× | 9868 | 73.5 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.377 † | 2.651 | 7.03× | 264959 | 79.1 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 6.834 | 9.741 | 1.43× | 14632 | 76.1 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1741968 (cap 1048576)


# searchdump sequential speed suite — os3-plain (3.9.0)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE; × faster median 2.16× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T16:23:36-05:00, finished 2026-12-12T17:15:39-05:00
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

## searchdump × os3-plain (3.9.0)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.679 | 3.622 | 2.16× | 59573 | 92.3 | — | PASS (NO_BASELINE) |
| restore-none | 12.626 | 20.984 | 1.66× | 7920 | 100.8 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.547 | 13.175 | 8.52× | 64659 | 108.3 | — | PASS (NO_BASELINE) |
| restore-gzip | 11.712 | 19.643 | 1.68× | 8538 | 103.3 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.547 | — | — | 64662 | 116.6 | — | PASS (NO_BASELINE) |
| restore-zstd | 12.202 | — | — | 8195 | 118.6 | — | PASS (NO_BASELINE) |
| copy | 13.714 | 21.319 | 1.55× | 7292 | 147.4 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.602 | — | — | 62435 | 90.3 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.130 | — | — | 46938 | 101.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 2.252 | — | — | 44407 | 114.0 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 2.684 | — | — | 37257 | 138.2 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.208 | — | — | 82771 | 149.5 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 1.420 | — | — | 70432 | 181.1 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.721 | — | — | 138705 | 201.3 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.956 | — | — | 104569 | 275.8 | — | PASS (NO_BASELINE) |
| dump-split-none | 1.543 | 3.729 | 2.42× | 64824 | 101.4 | — | PASS (NO_BASELINE) |
| restore-split-none | 13.082 | 26.883 | 2.05× | 7644 | 99.8 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.596 | 4.906 | 3.07× | 62644 | 115.6 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 12.931 | 24.471 | 1.89× | 7733 | 98.4 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.680 | — | — | 59512 | 126.0 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 11.510 | — | — | 8688 | 105.7 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.023 † | 0.679 | 29.52× | 43 | 27.1 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.079 † | 0.822 | 10.41× | 13 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.023 † | 0.678 | 29.48× | 43 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.207 † | 0.897 | 4.33× | 5 | 26.9 | — | PASS (NO_BASELINE) |
| restore-norefresh | 10.407 | 14.069 | 1.35× | 9609 | 106.6 | — | PASS (NO_BASELINE) |
| copy-norefresh | 11.195 | 14.648 | 1.31× | 8932 | 149.9 | — | PASS (NO_BASELINE) |
| dump-small | 0.942 | 2.157 | 2.29× | 106172 | 76.5 | — | PASS (NO_BASELINE) |
| restore-small | 6.390 | 12.573 | 1.97× | 15650 | 87.4 | — | PASS (NO_BASELINE) |
| dump-big | 1.227 | 3.753 | 3.06× | 27 | 299.0 | — | PASS (NO_BASELINE) |
| restore-big | 3.275 | 6.926 | 2.11× | 10 | 449.5 | — | PASS (NO_BASELINE) |
| dump-edge | 3.043 | — | — | 3100 | 327.3 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 3.469 | — | — | 2718 | 510.6 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 2.144 | 15.159 | 7.07× | 46637 | 74.9 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 20.997 | 41.219 | 1.96× | 4763 | 78.3 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.566 | 4.400 | 7.77× | 176555 | 72.7 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 7.168 | 12.545 | 1.75× | 13950 | 78.3 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.337 † | 2.673 | 7.93× | 296813 | 71.8 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 4.913 | 7.764 | 1.58× | 20353 | 78.6 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1081168 (cap 1048576)


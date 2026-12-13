# searchdump sequential speed suite — os13-secure (1.3.20)

**Results:** 35 PASS, 0 FAIL, 4 skipped/not-run, 35 NO_BASELINE; × faster median 1.90× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T12:20:24-05:00, finished 2026-12-12T13:15:55-05:00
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

## searchdump × os13-secure (1.3.20)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.366 | 4.157 | 1.76× | 42269 | 78.6 | — | PASS (NO_BASELINE) |
| restore-none | 13.905 | 20.560 | 1.48× | 7192 | 100.8 | — | PASS (NO_BASELINE) |
| dump-gzip | 2.053 | 15.784 | 7.69× | 48703 | 83.4 | — | PASS (NO_BASELINE) |
| restore-gzip | 13.855 | 20.523 | 1.48× | 7218 | 107.4 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.018 | — | — | 49560 | 92.8 | — | PASS (NO_BASELINE) |
| restore-zstd | 12.606 | — | — | 7933 | 104.3 | — | PASS (NO_BASELINE) |
| copy | 14.734 | 20.531 | 1.39× | 6787 | 129.2 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 2.052 | — | — | 48728 | 82.4 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s2 | 2.777 | — | — | 36011 | 102.3 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s4 | 1.620 | — | — | 61729 | 140.3 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s8 | 1.498 | — | — | 66755 | 188.2 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-split-none | 2.180 | 4.180 | 1.92× | 45878 | 76.0 | — | PASS (NO_BASELINE) |
| restore-split-none | 14.384 | 24.801 | 1.72× | 6952 | 102.5 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.966 | 5.460 | 2.78× | 50874 | 102.3 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 13.613 | 24.805 | 1.82× | 7346 | 106.6 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.136 | — | — | 46810 | 85.2 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 12.480 | — | — | 8013 | 102.9 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.027 † | 0.715 | 26.48× | 37 | 27.1 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.089 † | 0.861 | 9.67× | 11 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.026 † | 0.703 | 27.04× | 39 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.225 † | 0.919 | 4.08× | 4 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 10.973 | 14.580 | 1.33× | 9113 | 100.0 | — | PASS (NO_BASELINE) |
| copy-norefresh | 11.455 | 14.677 | 1.28× | 8730 | 136.8 | — | PASS (NO_BASELINE) |
| dump-small | 1.153 | 2.439 | 2.12× | 86731 | 58.2 | — | PASS (NO_BASELINE) |
| restore-small | 7.734 | 12.421 | 1.61× | 12930 | 84.2 | — | PASS (NO_BASELINE) |
| dump-big | 1.872 | 4.724 | 2.52× | 18 | 264.1 | — | PASS (NO_BASELINE) |
| restore-big | 5.930 | 10.037 | 1.69× | 6 | 438.6 | — | PASS (NO_BASELINE) |
| dump-edge | 4.130 | — | — | 2284 | 308.8 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 4.675 | — | — | 2017 | 501.4 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 3.020 | 16.624 | 5.50× | 33112 | 80.0 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 23.618 | 44.864 | 1.90× | 4234 | 81.1 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.742 | 4.956 | 6.68× | 134845 | 73.9 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 8.121 | 13.754 | 1.69× | 12314 | 79.1 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.433 † | 2.922 | 6.75× | 230802 | 78.0 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 5.804 | 8.851 | 1.52× | 17230 | 78.8 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1215728 (cap 1048576)


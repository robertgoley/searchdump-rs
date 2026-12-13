# searchdump sequential speed suite — es819-secure (8.19.23)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE; × faster median 2.02× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T07:17:10-05:00, finished 2026-12-12T08:10:17-05:00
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

## searchdump × es819-secure (8.19.23)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.283 | 4.242 | 1.86× | 43806 | 75.3 | — | PASS (NO_BASELINE) |
| restore-none | 10.629 | 17.991 | 1.69× | 9408 | 112.4 | — | PASS (NO_BASELINE) |
| dump-gzip | 2.185 | 13.093 | 5.99× | 45761 | 82.8 | — | PASS (NO_BASELINE) |
| restore-gzip | 10.326 | 18.084 | 1.75× | 9684 | 103.8 | — | PASS (NO_BASELINE) |
| dump-zstd | 2.209 | — | — | 45263 | 102.1 | — | PASS (NO_BASELINE) |
| restore-zstd | 10.413 | — | — | 9603 | 106.9 | — | PASS (NO_BASELINE) |
| copy | 11.141 | 18.363 | 1.65× | 8976 | 145.0 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 2.199 | — | — | 45484 | 80.7 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.621 | — | — | 38159 | 72.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 2.082 | — | — | 48024 | 112.3 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.371 | — | — | 72943 | 110.8 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.088 | — | — | 91880 | 142.0 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.723 | — | — | 138387 | 172.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.688 | — | — | 145424 | 206.5 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.451 † | — | — | 221964 | 236.8 | — | PASS (NO_BASELINE) |
| dump-split-none | 2.232 | 4.100 | 1.84× | 44802 | 80.7 | — | PASS (NO_BASELINE) |
| restore-split-none | 10.523 | 21.278 | 2.02× | 9503 | 104.6 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.068 | 5.152 | 2.49× | 48352 | 111.3 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 10.466 | 20.953 | 2.00× | 9555 | 106.6 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.204 | — | — | 45364 | 117.7 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 10.459 | — | — | 9561 | 103.0 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.025 † | 0.720 | 28.80× | 40 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.114 † | 0.906 | 7.95× | 9 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.024 † | 0.700 | 29.17× | 41 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.365 † | 1.056 | 2.89× | 3 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 9.941 | 13.678 | 1.38× | 10060 | 99.9 | — | PASS (NO_BASELINE) |
| copy-norefresh | 10.558 | 13.997 | 1.33× | 9472 | 144.1 | — | PASS (NO_BASELINE) |
| dump-small | 1.128 | 2.451 | 2.17× | 88686 | 65.3 | — | PASS (NO_BASELINE) |
| restore-small | 6.779 | 11.871 | 1.75× | 14752 | 87.9 | — | PASS (NO_BASELINE) |
| dump-big | 1.038 | 4.024 | 3.88× | 32 | 326.8 | — | PASS (NO_BASELINE) |
| restore-big | 3.566 | 7.611 | 2.13× | 9 | 453.0 | — | PASS (NO_BASELINE) |
| dump-edge | 2.638 | — | — | 3575 | 322.8 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 2.962 | — | — | 3184 | 509.9 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 2.345 | 15.941 | 6.80× | 42649 | 78.7 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 28.267 | 49.683 | 1.76× | 3538 | 80.3 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.617 | 4.693 | 7.61× | 162190 | 76.6 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 10.137 | 15.928 | 1.57× | 9865 | 80.9 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.385 † | 2.867 | 7.45× | 259470 | 75.6 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 8.458 | 10.015 | 1.18× | 11824 | 80.5 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1350504 (cap 1048576)


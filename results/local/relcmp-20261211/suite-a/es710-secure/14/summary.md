# searchdump sequential speed suite — es710-secure (7.10.2)

**Results:** 35 PASS, 0 FAIL, 4 skipped/not-run, 35 NO_BASELINE; × faster median 1.96× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-11T23:22:40-05:00, finished 2026-12-12T00:32:21-05:00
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

## searchdump × es710-secure (7.10.2)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 2.122 | 4.151 | 1.96× | 47118 | 75.1 | — | PASS (NO_BASELINE) |
| restore-none | 10.375 | 17.478 | 1.68× | 9639 | 95.3 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.956 | 13.093 | 6.69× | 51124 | 90.3 | — | PASS (NO_BASELINE) |
| restore-gzip | 10.211 | 17.167 | 1.68× | 9794 | 103.9 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.953 | — | — | 51200 | 86.7 | — | PASS (NO_BASELINE) |
| restore-zstd | 10.248 | — | — | 9758 | 111.6 | — | PASS (NO_BASELINE) |
| copy | 11.951 | 20.035 | 1.68× | 8367 | 136.9 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 2.319 | — | — | 43115 | 75.8 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s2 | 2.243 | — | — | 44590 | 69.7 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s4 | 2.323 | — | — | 43053 | 71.9 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s8 | 2.201 | — | — | 45438 | 72.2 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-split-none | 2.198 | 4.381 | 1.99× | 45505 | 76.7 | — | PASS (NO_BASELINE) |
| restore-split-none | 12.516 | 23.382 | 1.87× | 7990 | 103.6 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.023 | 5.799 | 2.87× | 49429 | 93.1 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 12.199 | 23.715 | 1.94× | 8197 | 108.0 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.297 | — | — | 43541 | 90.6 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 12.657 | — | — | 7901 | 106.3 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.031 † | 0.731 | 23.58× | 33 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.079 † | 0.846 | 10.71× | 13 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.031 † | 0.714 | 23.03× | 32 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.204 † | 0.921 | 4.51× | 5 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 10.344 | 13.775 | 1.33× | 9668 | 106.2 | — | PASS (NO_BASELINE) |
| copy-norefresh | 12.365 | 14.338 | 1.16× | 8087 | 133.2 | — | PASS (NO_BASELINE) |
| dump-small | 1.001 | 2.387 | 2.38× | 99888 | 56.6 | — | PASS (NO_BASELINE) |
| restore-small | 5.880 | 10.909 | 1.86× | 17007 | 79.9 | — | PASS (NO_BASELINE) |
| dump-big | 1.936 | 4.909 | 2.54× | 17 | 267.8 | — | PASS (NO_BASELINE) |
| restore-big | 5.539 | 9.390 | 1.70× | 6 | 437.4 | — | PASS (NO_BASELINE) |
| dump-edge | 5.052 | — | — | 1867 | 310.6 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 4.102 | — | — | 2299 | 530.5 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 3.055 | 17.113 | 5.60× | 32731 | 81.8 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 21.543 | 41.489 | 1.93× | 4642 | 82.2 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.841 | 4.996 | 5.94× | 118845 | 77.5 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 8.212 | 13.704 | 1.67× | 12178 | 78.2 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.496 † | 2.979 | 6.01× | 201669 | 75.8 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 5.602 | 8.602 | 1.54× | 17852 | 81.0 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1212712 (cap 1048576)


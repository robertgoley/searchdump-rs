# searchdump sequential speed suite — elasticsearch8-plain (8.6.1)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE; × faster median 1.99× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T03:40:00-05:00, finished 2026-12-12T04:25:38-05:00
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

## searchdump × elasticsearch8-plain (8.6.1)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.896 | 3.779 | 1.99× | 52731 | 99.6 | — | PASS (NO_BASELINE) |
| restore-none | 9.055 | 15.239 | 1.68× | 11044 | 106.4 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.762 | 13.288 | 7.54× | 56766 | 110.2 | — | PASS (NO_BASELINE) |
| restore-gzip | 8.629 | 15.176 | 1.76× | 11589 | 110.7 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.825 | — | — | 54809 | 104.4 | — | PASS (NO_BASELINE) |
| restore-zstd | 8.837 | — | — | 11317 | 122.2 | — | PASS (NO_BASELINE) |
| copy | 9.375 | 15.047 | 1.61× | 10667 | 150.2 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.851 | — | — | 54024 | 98.1 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.172 | — | — | 46034 | 95.7 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 1.938 | — | — | 51599 | 121.3 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 1.122 | — | — | 89107 | 131.8 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.022 | — | — | 97861 | 161.3 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 0.618 | — | — | 161902 | 202.1 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.601 | — | — | 166306 | 200.7 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.369 † | — | — | 270698 | 238.3 | — | PASS (NO_BASELINE) |
| dump-split-none | 1.863 | 3.677 | 1.97× | 53685 | 101.6 | — | PASS (NO_BASELINE) |
| restore-split-none | 9.485 | 18.719 | 1.97× | 10542 | 98.4 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.855 | 4.907 | 2.65× | 53912 | 109.7 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 9.637 | 18.604 | 1.93× | 10376 | 107.3 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.848 | — | — | 54115 | 119.5 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 9.661 | — | — | 10351 | 108.6 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.024 † | 0.675 | 28.12× | 42 | 26.9 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.067 † | 0.781 | 11.66× | 15 | 26.9 | — | PASS (NO_BASELINE) |
| settings-dump | 0.024 † | 0.683 | 28.46× | 42 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.223 † | 0.896 | 4.02× | 4 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 8.422 | 11.774 | 1.40× | 11874 | 109.8 | — | PASS (NO_BASELINE) |
| copy-norefresh | 9.035 | 12.156 | 1.35× | 11068 | 150.9 | — | PASS (NO_BASELINE) |
| dump-small | 0.939 | 2.178 | 2.32× | 106505 | 68.8 | — | PASS (NO_BASELINE) |
| restore-small | 5.334 | 9.713 | 1.82× | 18748 | 85.1 | — | PASS (NO_BASELINE) |
| dump-big | 0.847 | 3.738 | 4.41× | 39 | 335.2 | — | PASS (NO_BASELINE) |
| restore-big | 3.284 | 6.847 | 2.08× | 10 | 448.2 | — | PASS (NO_BASELINE) |
| dump-edge | 2.567 | — | — | 3674 | 311.4 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 2.694 | — | — | 3501 | 591.4 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 2.085 | 15.202 | 7.29× | 47973 | 74.1 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 26.314 | 46.069 | 1.75× | 3800 | 75.8 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.578 | 4.470 | 7.73× | 173045 | 73.6 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 9.126 | 14.056 | 1.54× | 10958 | 76.9 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.326 † | 2.731 | 8.38× | 307211 | 77.8 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 7.395 | 8.807 | 1.19× | 13522 | 77.9 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1888792 (cap 1048576)


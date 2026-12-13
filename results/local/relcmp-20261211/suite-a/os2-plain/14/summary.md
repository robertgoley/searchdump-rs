# searchdump sequential speed suite — os2-plain (2.19.7)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE; × faster median 2.10× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T13:44:08-05:00, finished 2026-12-12T14:32:41-05:00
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

## searchdump × os2-plain (2.19.7)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.900 | 3.746 | 1.97× | 52623 | 87.9 | — | PASS (NO_BASELINE) |
| restore-none | 10.558 | 18.755 | 1.78× | 9472 | 111.4 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.636 | 13.126 | 8.02× | 61116 | 105.5 | — | PASS (NO_BASELINE) |
| restore-gzip | 10.558 | 18.630 | 1.76× | 9472 | 109.6 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.665 | — | — | 60057 | 114.2 | — | PASS (NO_BASELINE) |
| restore-zstd | 10.276 | — | — | 9732 | 107.6 | — | PASS (NO_BASELINE) |
| copy | 10.931 | 20.199 | 1.85× | 9148 | 149.7 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.763 | — | — | 56722 | 93.2 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.244 | — | — | 44572 | 90.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 1.976 | — | — | 50594 | 115.2 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 2.505 | — | — | 39923 | 118.3 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.075 | — | — | 93040 | 158.6 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 1.326 | — | — | 75422 | 163.0 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.649 | — | — | 154111 | 213.3 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.840 | — | — | 119107 | 239.7 | — | PASS (NO_BASELINE) |
| dump-split-none | 1.779 | 3.876 | 2.18× | 56227 | 107.5 | — | PASS (NO_BASELINE) |
| restore-split-none | 10.983 | 22.840 | 2.08× | 9105 | 105.4 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.650 | 5.075 | 3.08× | 60615 | 126.8 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 11.249 | 22.552 | 2.00× | 8890 | 100.3 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.757 | — | — | 56924 | 128.5 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 11.759 | — | — | 8504 | 106.9 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.028 † | 0.688 | 24.57× | 36 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.086 † | 0.822 | 9.56× | 12 | 26.9 | — | PASS (NO_BASELINE) |
| settings-dump | 0.025 † | 0.669 | 26.76× | 40 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.230 † | 0.901 | 3.92× | 4 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 10.134 | 13.902 | 1.37× | 9868 | 111.4 | — | PASS (NO_BASELINE) |
| copy-norefresh | 10.751 | 13.799 | 1.28× | 9302 | 159.1 | — | PASS (NO_BASELINE) |
| dump-small | 1.051 | 2.207 | 2.10× | 95116 | 82.6 | — | PASS (NO_BASELINE) |
| restore-small | 6.352 | 10.989 | 1.73× | 15744 | 81.8 | — | PASS (NO_BASELINE) |
| dump-big | 0.940 | 3.973 | 4.23× | 35 | 265.1 | — | PASS (NO_BASELINE) |
| restore-big | 3.158 | 6.655 | 2.11× | 10 | 448.1 | — | PASS (NO_BASELINE) |
| dump-edge | 2.352 | — | — | 4010 | 386.0 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 2.838 | — | — | 3323 | 506.9 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 2.321 | 15.227 | 6.56× | 43079 | 76.4 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 20.736 | 40.388 | 1.95× | 4822 | 81.2 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.675 | 4.504 | 6.67× | 148178 | 77.5 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 6.913 | 12.340 | 1.79× | 14465 | 75.8 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.351 † | 2.664 | 7.59× | 284727 | 71.5 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 4.788 | 7.792 | 1.63× | 20886 | 73.6 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1192524 (cap 1048576)


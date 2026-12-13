# searchdump sequential speed suite — es710-plain (7.10.2)

**Results:** 35 PASS, 0 FAIL, 4 skipped/not-run, 35 NO_BASELINE; × faster median 2.46× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-11T22:09:10-05:00, finished 2026-12-11T22:58:35-05:00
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

## searchdump × es710-plain (7.10.2)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.407 | 3.457 | 2.46× | 71098 | 97.4 | — | PASS (NO_BASELINE) |
| restore-none | 8.506 | 15.573 | 1.83× | 11757 | 107.5 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.303 | 13.421 | 10.30× | 76718 | 105.7 | — | PASS (NO_BASELINE) |
| restore-gzip | 8.733 | 15.205 | 1.74× | 11451 | 115.3 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.351 | — | — | 74046 | 108.8 | — | PASS (NO_BASELINE) |
| restore-zstd | 8.625 | — | — | 11595 | 115.1 | — | PASS (NO_BASELINE) |
| copy | 9.034 | 15.343 | 1.70× | 11069 | 159.6 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.117 | — | — | 89507 | 104.4 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s2 | 1.258 | — | — | 79485 | 94.3 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s4 | 1.395 | — | — | 71668 | 97.6 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s8 | 1.509 | — | — | 66253 | 91.3 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-split-none | 1.270 | 3.394 | 2.67× | 78714 | 104.3 | — | PASS (NO_BASELINE) |
| restore-split-none | 9.520 | 18.896 | 1.98× | 10504 | 102.9 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.366 | 4.717 | 3.45× | 73228 | 119.9 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 9.391 | 19.050 | 2.03× | 10648 | 103.6 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.224 | — | — | 81727 | 140.6 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 9.543 | — | — | 10478 | 104.4 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.025 † | 0.679 | 27.16× | 39 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.064 † | 0.785 | 12.27× | 16 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.026 † | 0.671 | 25.81× | 38 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.190 † | 0.848 | 4.46× | 5 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 8.271 | 11.661 | 1.41× | 12091 | 111.1 | — | PASS (NO_BASELINE) |
| copy-norefresh | 8.747 | 11.900 | 1.36× | 11433 | 151.7 | — | PASS (NO_BASELINE) |
| dump-small | 0.635 | 2.033 | 3.20× | 157422 | 79.5 | — | PASS (NO_BASELINE) |
| restore-small | 4.977 | 9.585 | 1.93× | 20092 | 94.8 | — | PASS (NO_BASELINE) |
| dump-big | 0.995 | 3.830 | 3.85× | 33 | 295.4 | — | PASS (NO_BASELINE) |
| restore-big | 4.922 | 8.327 | 1.69× | 7 | 435.4 | — | PASS (NO_BASELINE) |
| dump-edge | 3.333 | — | — | 2829 | 318.4 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 3.014 | — | — | 3129 | 605.0 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 2.049 | 14.926 | 7.28× | 48815 | 79.9 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 20.400 | 39.031 | 1.91× | 4902 | 78.2 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.569 | 4.427 | 7.78× | 175805 | 75.2 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 7.020 | 12.150 | 1.73× | 14245 | 76.6 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.330 † | 2.678 | 8.12× | 302968 | 73.5 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 4.853 | 7.884 | 1.62× | 20604 | 74.2 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1877592 (cap 1048576)


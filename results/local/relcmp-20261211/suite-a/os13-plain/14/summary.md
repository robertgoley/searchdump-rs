# searchdump sequential speed suite — os13-plain (1.3.20)

**Results:** 35 PASS, 0 FAIL, 4 skipped/not-run, 35 NO_BASELINE; × faster median 2.11× over 25 Node-compared cases

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T11:12:30-05:00, finished 2026-12-12T11:57:44-05:00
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

## searchdump × os13-plain (1.3.20)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.781 | 3.765 | 2.11× | 56160 | 97.8 | — | PASS (NO_BASELINE) |
| restore-none | 10.075 | 16.632 | 1.65× | 9925 | 111.1 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.707 | 13.527 | 7.92× | 58588 | 106.2 | — | PASS (NO_BASELINE) |
| restore-gzip | 9.892 | 16.687 | 1.69× | 10110 | 110.2 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.848 | — | — | 54123 | 108.2 | — | PASS (NO_BASELINE) |
| restore-zstd | 10.024 | — | — | 9976 | 116.2 | — | PASS (NO_BASELINE) |
| copy | 10.408 | 16.635 | 1.60× | 9608 | 151.3 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.711 | — | — | 58443 | 89.0 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s2 | 1.948 | — | — | 51331 | 122.3 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s4 | 1.082 | — | — | 92430 | 171.0 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s8 | 0.652 | — | — | 153284 | 250.1 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-split-none | 1.773 | 3.770 | 2.13× | 56405 | 105.7 | — | PASS (NO_BASELINE) |
| restore-split-none | 10.822 | 20.151 | 1.86× | 9241 | 101.2 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.653 | 5.029 | 3.04× | 60480 | 104.7 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 10.851 | 20.348 | 1.88× | 9216 | 99.5 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.651 | — | — | 60584 | 126.6 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 10.860 | — | — | 9208 | 99.9 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.025 † | 0.688 | 27.52× | 40 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.062 † | 0.787 | 12.69× | 16 | 26.9 | — | PASS (NO_BASELINE) |
| settings-dump | 0.023 † | 0.669 | 29.09× | 44 | 26.9 | — | PASS (NO_BASELINE) |
| settings-restore | 0.183 † | 0.859 | 4.69× | 6 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 9.658 | 13.033 | 1.35× | 10354 | 105.4 | — | PASS (NO_BASELINE) |
| copy-norefresh | 10.270 | 13.349 | 1.30× | 9737 | 154.5 | — | PASS (NO_BASELINE) |
| dump-small | 0.950 | 2.211 | 2.33× | 105293 | 72.9 | — | PASS (NO_BASELINE) |
| restore-small | 5.826 | 10.112 | 1.74× | 17163 | 87.7 | — | PASS (NO_BASELINE) |
| dump-big | 0.985 | 3.877 | 3.94× | 34 | 319.4 | — | PASS (NO_BASELINE) |
| restore-big | 5.066 | 8.683 | 1.71× | 6 | 434.5 | — | PASS (NO_BASELINE) |
| dump-edge | 2.810 | — | — | 3357 | 334.0 | — | PASS (NO_BASELINE); NODE_DIFF |
| restore-edge | 3.673 | — | — | 2568 | 520.6 | — | PASS (NO_BASELINE); NODE_FAIL |
| multi-dump-p1 | 2.057 | 15.248 | 7.41× | 48617 | 76.6 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 21.668 | 40.546 | 1.87× | 4615 | 75.2 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.588 | 4.552 | 7.74× | 169992 | 71.6 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 7.275 | 12.671 | 1.74× | 13745 | 78.0 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.331 † | 2.730 | 8.25× | 302502 | 70.0 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 5.018 | 7.897 | 1.57× | 19928 | 77.0 | — | PASS (NO_BASELINE) |

Node (informational, not an rs failure): dump-edge/node/rep-1: NODE_DIFF: edverify diff dump-edge-node-warmup: document sets differ (report verify-dump-edge-node-warmup.json)

Node (informational, not an rs failure): restore-edge/node/rep-1: NODE_FAIL: metrics/write/RSS gate: schema errors=[] failed_writes=None max_rss_kb=1111696 (cap 1048576)


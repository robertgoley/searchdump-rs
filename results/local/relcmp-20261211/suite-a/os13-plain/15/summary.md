# searchdump sequential speed suite — os13-plain (1.3.20)

**Results:** 35 PASS, 0 FAIL, 4 skipped/not-run, 35 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T11:57:44-05:00, finished 2026-12-12T12:20:22-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × os13-plain (1.3.20)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.840 | — | — | 54352 | 97.3 | — | PASS (NO_BASELINE) |
| restore-none | 10.104 | — | — | 9897 | 103.0 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.817 | — | — | 55024 | 107.2 | — | PASS (NO_BASELINE) |
| restore-gzip | 10.543 | — | — | 9485 | 108.0 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.776 | — | — | 56322 | 106.9 | — | PASS (NO_BASELINE) |
| restore-zstd | 10.373 | — | — | 9640 | 109.0 | — | PASS (NO_BASELINE) |
| copy | 10.422 | — | — | 9595 | 147.0 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.889 | — | — | 52934 | 89.1 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s2 | 1.926 | — | — | 51918 | 127.4 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s4 | 1.024 | — | — | 97667 | 174.2 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s8 | 0.653 | — | — | 153094 | 246.0 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-split-none | 1.746 | — | — | 57258 | 99.9 | — | PASS (NO_BASELINE) |
| restore-split-none | 10.857 | — | — | 9211 | 99.7 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.848 | — | — | 54116 | 140.7 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 11.070 | — | — | 9034 | 103.8 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.921 | — | — | 52062 | 122.3 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 10.824 | — | — | 9239 | 101.5 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.028 † | — | — | 36 | 26.9 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.074 † | — | — | 14 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.029 † | — | — | 35 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.212 † | — | — | 5 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 9.431 | — | — | 10603 | 112.4 | — | PASS (NO_BASELINE) |
| copy-norefresh | 10.209 | — | — | 9795 | 139.3 | — | PASS (NO_BASELINE) |
| dump-small | 0.975 | — | — | 102586 | 73.9 | — | PASS (NO_BASELINE) |
| restore-small | 6.004 | — | — | 16656 | 86.3 | — | PASS (NO_BASELINE) |
| dump-big | 1.076 | — | — | 31 | 306.9 | — | PASS (NO_BASELINE) |
| restore-big | 5.358 | — | — | 6 | 435.6 | — | PASS (NO_BASELINE) |
| dump-edge | 2.879 | — | — | 3276 | 332.1 | — | PASS (NO_BASELINE) |
| restore-edge | 4.075 | — | — | 2314 | 565.0 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 2.166 | — | — | 46172 | 73.8 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 22.085 | — | — | 4528 | 75.8 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.597 | — | — | 167445 | 76.2 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 7.513 | — | — | 13310 | 72.9 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.338 † | — | — | 295651 | 77.1 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 4.993 | — | — | 20029 | 78.4 | — | PASS (NO_BASELINE) |


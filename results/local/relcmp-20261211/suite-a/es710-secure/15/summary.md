# searchdump sequential speed suite — es710-secure (7.10.2)

**Results:** 35 PASS, 0 FAIL, 4 skipped/not-run, 35 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T00:32:22-05:00, finished 2026-12-12T01:05:40-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × es710-secure (7.10.2)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.994 | — | — | 50154 | 78.8 | — | PASS (NO_BASELINE) |
| restore-none | 10.380 | — | — | 9634 | 103.7 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.659 | — | — | 60274 | 84.4 | — | PASS (NO_BASELINE) |
| restore-gzip | 10.591 | — | — | 9442 | 107.4 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.680 | — | — | 59534 | 97.9 | — | PASS (NO_BASELINE) |
| restore-zstd | 10.268 | — | — | 9739 | 110.7 | — | PASS (NO_BASELINE) |
| copy | 10.654 | — | — | 9386 | 139.1 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 2.206 | — | — | 45334 | 72.5 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s2 | 2.165 | — | — | 46195 | 73.9 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s4 | 2.128 | — | — | 46998 | 71.6 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-scroll-s8 | 2.193 | — | — | 45609 | 72.2 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | — | — | — | — | — | — | SKIP: conservative cross-distribution PIT exclusion (ES 7.10 / OS 1.3) |
| dump-split-none | 2.215 | — | — | 45144 | 80.5 | — | PASS (NO_BASELINE) |
| restore-split-none | 12.393 | — | — | 8069 | 100.5 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.107 | — | — | 47453 | 95.4 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 11.818 | — | — | 8462 | 106.8 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.250 | — | — | 44439 | 101.0 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 11.913 | — | — | 8394 | 107.5 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.032 † | — | — | 32 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.088 † | — | — | 11 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.033 † | — | — | 31 | 27.1 | — | PASS (NO_BASELINE) |
| settings-restore | 0.222 † | — | — | 4 | 27.1 | — | PASS (NO_BASELINE) |
| restore-norefresh | 10.531 | — | — | 9495 | 103.8 | — | PASS (NO_BASELINE) |
| copy-norefresh | 11.537 | — | — | 8668 | 137.6 | — | PASS (NO_BASELINE) |
| dump-small | 0.964 | — | — | 103766 | 60.8 | — | PASS (NO_BASELINE) |
| restore-small | 6.100 | — | — | 16393 | 94.1 | — | PASS (NO_BASELINE) |
| dump-big | 1.964 | — | — | 17 | 265.6 | — | PASS (NO_BASELINE) |
| restore-big | 5.793 | — | — | 6 | 438.2 | — | PASS (NO_BASELINE) |
| dump-edge | 5.000 | — | — | 1886 | 289.9 | — | PASS (NO_BASELINE) |
| restore-edge | 4.181 | — | — | 2256 | 556.3 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 3.149 | — | — | 31754 | 78.3 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 21.625 | — | — | 4624 | 84.3 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.837 | — | — | 119494 | 80.3 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 7.964 | — | — | 12556 | 80.5 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.465 † | — | — | 215023 | 78.2 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 5.605 | — | — | 17843 | 77.7 | — | PASS (NO_BASELINE) |


# searchdump sequential speed suite — os2-plain (2.19.7)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T14:32:42-05:00, finished 2026-12-12T14:57:29-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × os2-plain (2.19.7)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.865 | — | — | 53608 | 92.6 | — | PASS (NO_BASELINE) |
| restore-none | 10.912 | — | — | 9164 | 103.1 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.771 | — | — | 56452 | 103.7 | — | PASS (NO_BASELINE) |
| restore-gzip | 10.993 | — | — | 9097 | 108.0 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.712 | — | — | 58412 | 113.3 | — | PASS (NO_BASELINE) |
| restore-zstd | 10.907 | — | — | 9168 | 111.0 | — | PASS (NO_BASELINE) |
| copy | 12.268 | — | — | 8152 | 151.1 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.868 | — | — | 53529 | 99.1 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.375 | — | — | 42112 | 97.4 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 1.973 | — | — | 50683 | 121.0 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 2.511 | — | — | 39830 | 126.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.074 | — | — | 93152 | 155.6 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 1.372 | — | — | 72906 | 153.1 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.657 | — | — | 152285 | 185.7 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.807 | — | — | 123886 | 238.1 | — | PASS (NO_BASELINE) |
| dump-split-none | 1.778 | — | — | 56234 | 104.6 | — | PASS (NO_BASELINE) |
| restore-split-none | 11.243 | — | — | 8894 | 102.6 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.011 | — | — | 49731 | 118.9 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 11.277 | — | — | 8868 | 109.7 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.860 | — | — | 53757 | 133.1 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 11.342 | — | — | 8817 | 107.5 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.026 † | — | — | 38 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.093 † | — | — | 11 | 26.9 | — | PASS (NO_BASELINE) |
| settings-dump | 0.026 † | — | — | 38 | 26.9 | — | PASS (NO_BASELINE) |
| settings-restore | 0.229 † | — | — | 4 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 10.611 | — | — | 9424 | 106.0 | — | PASS (NO_BASELINE) |
| copy-norefresh | 11.540 | — | — | 8665 | 155.9 | — | PASS (NO_BASELINE) |
| dump-small | 1.062 | — | — | 94156 | 75.5 | — | PASS (NO_BASELINE) |
| restore-small | 6.295 | — | — | 15886 | 84.5 | — | PASS (NO_BASELINE) |
| dump-big | 1.047 | — | — | 32 | 321.4 | — | PASS (NO_BASELINE) |
| restore-big | 3.341 | — | — | 10 | 449.6 | — | PASS (NO_BASELINE) |
| dump-edge | 2.687 | — | — | 3510 | 321.2 | — | PASS (NO_BASELINE) |
| restore-edge | 2.966 | — | — | 3179 | 508.2 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 2.631 | — | — | 38010 | 75.8 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 20.929 | — | — | 4778 | 73.9 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.676 | — | — | 147898 | 78.0 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 7.302 | — | — | 13695 | 80.6 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.375 † | — | — | 266848 | 77.2 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 4.979 | — | — | 20085 | 77.5 | — | PASS (NO_BASELINE) |


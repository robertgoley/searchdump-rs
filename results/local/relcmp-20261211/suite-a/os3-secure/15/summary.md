# searchdump sequential speed suite — os3-secure (3.9.0)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T18:41:10-05:00, finished 2026-12-12T19:13:10-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × os3-secure (3.9.0)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.987 | — | — | 50337 | 71.7 | — | PASS (NO_BASELINE) |
| restore-none | 13.493 | — | — | 7411 | 105.3 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.905 | — | — | 52483 | 84.2 | — | PASS (NO_BASELINE) |
| restore-gzip | 13.697 | — | — | 7301 | 104.4 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.880 | — | — | 53202 | 91.3 | — | PASS (NO_BASELINE) |
| restore-zstd | 14.259 | — | — | 7013 | 101.5 | — | PASS (NO_BASELINE) |
| copy | 14.128 | — | — | 7078 | 135.5 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.938 | — | — | 51596 | 75.1 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.369 | — | — | 42221 | 70.6 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 2.382 | — | — | 41984 | 106.9 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 2.847 | — | — | 35124 | 103.7 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 2.341 | — | — | 42711 | 138.0 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 1.740 | — | — | 57471 | 142.1 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.920 | — | — | 108697 | 225.1 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 1.117 | — | — | 89505 | 249.5 | — | PASS (NO_BASELINE) |
| dump-split-none | 2.122 | — | — | 47124 | 79.8 | — | PASS (NO_BASELINE) |
| restore-split-none | 13.782 | — | — | 7256 | 99.4 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 2.023 | — | — | 49442 | 104.1 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 14.632 | — | — | 6834 | 98.1 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 2.069 | — | — | 48335 | 102.5 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 13.888 | — | — | 7200 | 98.6 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.028 † | — | — | 36 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.117 † | — | — | 8 | 26.5 | — | PASS (NO_BASELINE) |
| settings-dump | 0.029 † | — | — | 34 | 27.0 | — | PASS (NO_BASELINE) |
| settings-restore | 0.268 † | — | — | 4 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 13.562 | — | — | 7373 | 99.8 | — | PASS (NO_BASELINE) |
| copy-norefresh | 13.380 | — | — | 7474 | 140.9 | — | PASS (NO_BASELINE) |
| dump-small | 1.151 | — | — | 86854 | 74.5 | — | PASS (NO_BASELINE) |
| restore-small | 7.387 | — | — | 13538 | 76.2 | — | PASS (NO_BASELINE) |
| dump-big | 1.646 | — | — | 20 | 241.9 | — | PASS (NO_BASELINE) |
| restore-big | 3.982 | — | — | 8 | 438.7 | — | PASS (NO_BASELINE) |
| dump-edge | 4.020 | — | — | 2346 | 323.0 | — | PASS (NO_BASELINE) |
| restore-edge | 4.222 | — | — | 2234 | 505.6 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 2.914 | — | — | 34314 | 76.1 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 23.842 | — | — | 4194 | 80.6 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.747 | — | — | 133792 | 74.3 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 8.242 | — | — | 12132 | 78.0 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.692 | — | — | 144447 | 80.4 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 5.521 | — | — | 18112 | 79.6 | — | PASS (NO_BASELINE) |


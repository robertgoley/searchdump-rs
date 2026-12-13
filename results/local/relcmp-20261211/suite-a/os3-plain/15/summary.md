# searchdump sequential speed suite — os3-plain (3.9.0)

**Results:** 39 PASS, 0 FAIL, 0 skipped/not-run, 39 NO_BASELINE

- git `91da110fad10946642c0b7c7fe746bb233f2e8c9`
- started 2026-12-12T17:15:39-05:00, finished 2026-12-12T17:42:19-05:00
- tier L0, limit 2000, heap 1024 MB, 3 reps
- searchdump sha256 `f0173c78d081…`
- searchdump-multi sha256 `81363e9a9f5c…`

Legend: "× faster" is Node wall / searchdump wall (higher means searchdump is faster).
NODE_DIFF = Node's output differs in value from the source (e.g. integers above 2^53);
NODE_FAIL = Node errored; NODE_TIMEOUT = Node exceeded the per-command limit and was killed.
All three are recorded for comparison only and never fail a searchdump case.
Node SLOWER is a warning, never a baseline failure. Missing baselines are not regression-tested.
† Wall time is below 0.5 s (around the 0.1 s timer resolution); treat that ratio as indicative only.

## searchdump × os3-plain (3.9.0)

| Case | searchdump s | Node s | × faster | searchdump docs/s | peak RSS MB | Baseline wall delta | Status |
|---|---:|---:|---:|---:|---:|---:|---|
| dump-none | 1.662 | — | — | 60155 | 107.8 | — | PASS (NO_BASELINE) |
| restore-none | 12.662 | — | — | 7898 | 100.5 | — | PASS (NO_BASELINE) |
| dump-gzip | 1.510 | — | — | 66245 | 102.8 | — | PASS (NO_BASELINE) |
| restore-gzip | 12.084 | — | — | 8276 | 105.5 | — | PASS (NO_BASELINE) |
| dump-zstd | 1.440 | — | — | 69444 | 106.7 | — | PASS (NO_BASELINE) |
| restore-zstd | 11.662 | — | — | 8575 | 109.7 | — | PASS (NO_BASELINE) |
| copy | 12.194 | — | — | 8200 | 153.9 | — | PASS (NO_BASELINE) |
| dump-scroll-s1 | 1.451 | — | — | 68895 | 101.1 | — | PASS (NO_BASELINE) |
| dump-pit-s1 | 2.842 | — | — | 35189 | 97.9 | — | PASS (NO_BASELINE) |
| dump-scroll-s2 | 2.603 | — | — | 38418 | 122.7 | — | PASS (NO_BASELINE) |
| dump-pit-s2 | 2.956 | — | — | 33830 | 136.0 | — | PASS (NO_BASELINE) |
| dump-scroll-s4 | 1.358 | — | — | 73637 | 161.7 | — | PASS (NO_BASELINE) |
| dump-pit-s4 | 1.562 | — | — | 64034 | 177.4 | — | PASS (NO_BASELINE) |
| dump-scroll-s8 | 0.695 | — | — | 143969 | 204.3 | — | PASS (NO_BASELINE) |
| dump-pit-s8 | 0.927 | — | — | 107836 | 259.5 | — | PASS (NO_BASELINE) |
| dump-split-none | 1.542 | — | — | 64846 | 113.3 | — | PASS (NO_BASELINE) |
| restore-split-none | 11.487 | — | — | 8706 | 99.7 | — | PASS (NO_BASELINE) |
| dump-split-gzip | 1.558 | — | — | 64190 | 131.1 | — | PASS (NO_BASELINE) |
| restore-split-gzip | 11.435 | — | — | 8745 | 103.5 | — | PASS (NO_BASELINE) |
| dump-split-zstd | 1.670 | — | — | 59886 | 120.0 | — | PASS (NO_BASELINE) |
| restore-split-zstd | 12.619 | — | — | 7924 | 105.6 | — | PASS (NO_BASELINE) |
| mapping-dump | 0.024 † | — | — | 41 | 27.0 | — | PASS (NO_BASELINE) |
| mapping-restore | 0.081 † | — | — | 12 | 27.0 | — | PASS (NO_BASELINE) |
| settings-dump | 0.025 † | — | — | 40 | 26.9 | — | PASS (NO_BASELINE) |
| settings-restore | 0.222 † | — | — | 4 | 27.0 | — | PASS (NO_BASELINE) |
| restore-norefresh | 10.513 | — | — | 9512 | 108.1 | — | PASS (NO_BASELINE) |
| copy-norefresh | 10.905 | — | — | 9170 | 147.5 | — | PASS (NO_BASELINE) |
| dump-small | 0.944 | — | — | 105901 | 75.0 | — | PASS (NO_BASELINE) |
| restore-small | 6.074 | — | — | 16465 | 90.1 | — | PASS (NO_BASELINE) |
| dump-big | 1.020 | — | — | 32 | 273.4 | — | PASS (NO_BASELINE) |
| restore-big | 3.445 | — | — | 10 | 449.6 | — | PASS (NO_BASELINE) |
| dump-edge | 2.475 | — | — | 3811 | 389.7 | — | PASS (NO_BASELINE) |
| restore-edge | 2.635 | — | — | 3579 | 505.0 | — | PASS (NO_BASELINE) |
| multi-dump-p1 | 2.257 | — | — | 44308 | 73.4 | — | PASS (NO_BASELINE) |
| multi-restore-p1 | 20.875 | — | — | 4790 | 75.1 | — | PASS (NO_BASELINE) |
| multi-dump-p4 | 0.599 | — | — | 167021 | 75.0 | — | PASS (NO_BASELINE) |
| multi-restore-p4 | 7.922 | — | — | 12623 | 81.6 | — | PASS (NO_BASELINE) |
| multi-dump-p8 | 0.612 | — | — | 163295 | 73.6 | — | PASS (NO_BASELINE) |
| multi-restore-p8 | 4.910 | — | — | 20365 | 80.8 | — | PASS (NO_BASELINE) |


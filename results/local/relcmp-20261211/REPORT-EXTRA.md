# Extra headlines

Same quiet-host run as `README.md`. Not mixed with November.

| Group | Node | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| all compared cases (median ×) | 1.00× | 1.89× | 1.92× |
| dump none/gzip | 1.00× | 4.22× | 4.18× |
| restore none/gzip | 1.00× | 1.68× | 1.68× |
| copy | 1.00× | 1.60× | 1.64× |
| split dump/restore | 1.00× | 2.00× | 2.01× |
| multi p1 / p4 / p8 | 1.00× | 1.89× | 1.85× |
| low-mem dump+load, cells both passed | 1.00× | — | — |

Low-mem ratios are blank because Node failed the dump on 16 of 28 dump cells, so most release cells do not have a Node time to divide by. Pass counts are in `README.md`.

## More than 25% slower than 1.4.0

Ratio is 1.4 wall / 1.5 wall. Higher means 1.5.0 is faster. Listed when that ratio is below 0.75 and both walls are at least 0.5 s.

| Engine | Case | 1.4.0 s | 1.5.0 s | × |
|---|---|---:|---:|---:|
| es717-secure | dump-scroll-s4 | 1.187 | 1.666 | 0.71× |
| es717-secure | dump-scroll-s8 | 0.714 | 4.018 | 0.18× |
| os3-plain | dump-pit-s1 | 2.130 | 2.842 | 0.75× |
| os3-secure | dump-scroll-s4 | 1.222 | 2.341 | 0.52× |
| os3-secure | restore-edge | 3.138 | 4.222 | 0.74× |

## Slower than Node

None. No Node-compared case with both walls at least 0.5 s had a tool wall greater than the Node wall.

`restore-edge` is `NODE_FAIL` and `dump-edge` is `NODE_DIFF` on the engines where Node did not produce a comparable time. Those are Node notes, not searchdump failures, and they are not in the headline median.


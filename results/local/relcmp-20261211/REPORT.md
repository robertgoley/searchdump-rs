# Node / 1.4.0 / 1.5.0 comparison

Ratios in Node-compared rows are Node wall / tool wall. Rust-only rows (zstd, scroll slices, PIT slices) are labeled `× vs 1.4.0`. A cell is filled only when that run passed the correctness gate. Walls under 0.5 s are marked † and are excluded from headline medians. `dump-pit-*` on ES 7.10 and OpenSearch 1.3 is SKIP, not FAIL.

## es710-plain

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 3.457 | 1.407 2.46× | 1.337 2.59× |
| restore-none | 15.573 | 8.506 1.83× | 9.233 1.69× |
| dump-gzip | 13.421 | 1.303 10.30× | 1.388 9.67× |
| restore-gzip | 15.205 | 8.733 1.74× | 8.853 1.72× |
| dump-zstd | — | 1.351 | 1.419 0.95× vs 1.4.0 |
| restore-zstd | — | 8.625 | 8.777 0.98× vs 1.4.0 |
| copy | 15.343 | 9.034 1.70× | 9.340 1.64× |
| dump-scroll-s1 | — | 1.117 | 1.277 0.87× vs 1.4.0 |
| dump-pit-s1 | — | SKIP | SKIP |
| dump-scroll-s2 | — | 1.258 | 1.266 0.99× vs 1.4.0 |
| dump-pit-s2 | — | SKIP | SKIP |
| dump-scroll-s4 | — | 1.395 | 1.228 1.14× vs 1.4.0 |
| dump-pit-s4 | — | SKIP | SKIP |
| dump-scroll-s8 | — | 1.509 | 1.301 1.16× vs 1.4.0 |
| dump-pit-s8 | — | SKIP | SKIP |
| dump-split-none | 3.394 | 1.270 2.67× | 1.082 3.14× |
| restore-split-none | 18.896 | 9.520 1.98× | 9.695 1.95× |
| dump-split-gzip | 4.717 | 1.366 3.45× | 1.359 3.47× |
| restore-split-gzip | 19.050 | 9.391 2.03× | 9.444 2.02× |
| dump-split-zstd | — | 1.224 | 1.260 0.97× vs 1.4.0 |
| restore-split-zstd | — | 9.543 | 9.749 0.98× vs 1.4.0 |
| mapping-dump | 0.679 | 0.025† | 0.024† |
| mapping-restore | 0.785 | 0.064† | 0.067† |
| settings-dump | 0.671 | 0.026† | 0.025† |
| settings-restore | 0.848 | 0.190† | 0.192† |
| restore-norefresh | 11.661 | 8.271 1.41× | 8.438 1.38× |
| copy-norefresh | 11.900 | 8.747 1.36× | 8.958 1.33× |
| dump-small | 2.033 | 0.635 3.20× | 0.636 3.20× |
| restore-small | 9.585 | 4.977 1.93× | 5.938 1.61× |
| dump-big | 3.830 | 0.995 3.85× | 1.007 3.80× |
| restore-big | 8.327 | 4.922 1.69× | 4.934 1.69× |
| dump-edge | — | 3.333 | 3.260 |
| restore-edge | — | 3.014 | 3.153 |
| multi-dump-p1 | 14.926 | 2.049 7.28× | 2.093 7.13× |
| multi-restore-p1 | 39.031 | 20.400 1.91× | 21.391 1.82× |
| multi-dump-p4 | 4.427 | 0.569 7.78× | 0.595 7.44× |
| multi-restore-p4 | 12.150 | 7.020 1.73× | 7.111 1.71× |
| multi-dump-p8 | 2.678 | 0.330† | 0.325† |
| multi-restore-p8 | 7.884 | 4.853 1.62× | 4.924 1.60× |

## es710-secure

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 4.151 | 2.122 1.96× | 1.994 2.08× |
| restore-none | 17.478 | 10.375 1.68× | 10.380 1.68× |
| dump-gzip | 13.093 | 1.956 6.69× | 1.659 7.89× |
| restore-gzip | 17.167 | 10.211 1.68× | 10.591 1.62× |
| dump-zstd | — | 1.953 | 1.680 1.16× vs 1.4.0 |
| restore-zstd | — | 10.248 | 10.268 1.00× vs 1.4.0 |
| copy | 20.035 | 11.951 1.68× | 10.654 1.88× |
| dump-scroll-s1 | — | 2.319 | 2.206 1.05× vs 1.4.0 |
| dump-pit-s1 | — | SKIP | SKIP |
| dump-scroll-s2 | — | 2.243 | 2.165 1.04× vs 1.4.0 |
| dump-pit-s2 | — | SKIP | SKIP |
| dump-scroll-s4 | — | 2.323 | 2.128 1.09× vs 1.4.0 |
| dump-pit-s4 | — | SKIP | SKIP |
| dump-scroll-s8 | — | 2.201 | 2.193 1.00× vs 1.4.0 |
| dump-pit-s8 | — | SKIP | SKIP |
| dump-split-none | 4.381 | 2.198 1.99× | 2.215 1.98× |
| restore-split-none | 23.382 | 12.516 1.87× | 12.393 1.89× |
| dump-split-gzip | 5.799 | 2.023 2.87× | 2.107 2.75× |
| restore-split-gzip | 23.715 | 12.199 1.94× | 11.818 2.01× |
| dump-split-zstd | — | 2.297 | 2.250 1.02× vs 1.4.0 |
| restore-split-zstd | — | 12.657 | 11.913 1.06× vs 1.4.0 |
| mapping-dump | 0.731 | 0.031† | 0.032† |
| mapping-restore | 0.846 | 0.079† | 0.088† |
| settings-dump | 0.714 | 0.031† | 0.033† |
| settings-restore | 0.921 | 0.204† | 0.222† |
| restore-norefresh | 13.775 | 10.344 1.33× | 10.531 1.31× |
| copy-norefresh | 14.338 | 12.365 1.16× | 11.537 1.24× |
| dump-small | 2.387 | 1.001 2.38× | 0.964 2.48× |
| restore-small | 10.909 | 5.880 1.86× | 6.100 1.79× |
| dump-big | 4.909 | 1.936 2.54× | 1.964 2.50× |
| restore-big | 9.390 | 5.539 1.70× | 5.793 1.62× |
| dump-edge | — | 5.052 | 5.000 |
| restore-edge | — | 4.102 | 4.181 |
| multi-dump-p1 | 17.113 | 3.055 5.60× | 3.149 5.43× |
| multi-restore-p1 | 41.489 | 21.543 1.93× | 21.625 1.92× |
| multi-dump-p4 | 4.996 | 0.841 5.94× | 0.837 5.97× |
| multi-restore-p4 | 13.704 | 8.212 1.67× | 7.964 1.72× |
| multi-dump-p8 | 2.979 | 0.496† | 0.465† |
| multi-restore-p8 | 8.602 | 5.602 1.54× | 5.605 1.53× |

## es717-plain

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 3.833 | 1.984 1.93× | 1.911 2.01× |
| restore-none | 16.348 | 10.026 1.63× | 9.952 1.64× |
| dump-gzip | 13.242 | 1.753 7.55× | 1.715 7.72× |
| restore-gzip | 16.676 | 9.924 1.68× | 10.223 1.63× |
| dump-zstd | — | 1.427 | 1.866 0.76× vs 1.4.0 |
| restore-zstd | — | 9.933 | 9.962 1.00× vs 1.4.0 |
| copy | 16.529 | 10.685 1.55× | 10.451 1.58× |
| dump-scroll-s1 | — | 1.815 | 1.888 0.96× vs 1.4.0 |
| dump-pit-s1 | — | 2.114 | 2.070 1.02× vs 1.4.0 |
| dump-scroll-s2 | — | 1.920 | 1.878 1.02× vs 1.4.0 |
| dump-pit-s2 | — | 1.128 | 1.115 1.01× vs 1.4.0 |
| dump-scroll-s4 | — | 1.027 | 1.038 0.99× vs 1.4.0 |
| dump-pit-s4 | — | 0.648 | 0.624 1.04× vs 1.4.0 |
| dump-scroll-s8 | — | 0.678 | 0.666 1.02× vs 1.4.0 |
| dump-pit-s8 | — | 0.410† | 0.365† |
| dump-split-none | 3.933 | 1.852 2.12× | 1.858 2.12× |
| restore-split-none | 21.683 | 11.255 1.93× | 11.211 1.93× |
| dump-split-gzip | 5.137 | 1.720 2.99× | 1.711 3.00× |
| restore-split-gzip | 21.658 | 11.623 1.86× | 11.274 1.92× |
| dump-split-zstd | — | 1.866 | 1.592 1.17× vs 1.4.0 |
| restore-split-zstd | — | 11.965 | 11.352 1.05× vs 1.4.0 |
| mapping-dump | 0.676 | 0.025† | 0.025† |
| mapping-restore | 0.801 | 0.081† | 0.070† |
| settings-dump | 0.677 | 0.026† | 0.023† |
| settings-restore | 0.854 | 0.183† | 0.189† |
| restore-norefresh | 13.056 | 9.658 1.35× | 9.850 1.33× |
| copy-norefresh | 13.168 | 10.300 1.28× | 10.449 1.26× |
| dump-small | 2.249 | 1.011 2.22× | 0.958 2.35× |
| restore-small | 10.884 | 5.879 1.85× | 6.391 1.70× |
| dump-big | 4.043 | 1.085 3.73× | 0.990 4.08× |
| restore-big | 8.905 | 5.491 1.62× | 5.395 1.65× |
| dump-edge | — | 2.604 | 2.420 |
| restore-edge | — | 4.097 | 4.107 |
| multi-dump-p1 | 15.373 | 2.655 5.79× | 2.152 7.14× |
| multi-restore-p1 | 46.103 | 25.815 1.79× | 24.849 1.86× |
| multi-dump-p4 | 4.483 | 0.685 6.54× | 0.579 7.74× |
| multi-restore-p4 | 15.252 | 10.134 1.51× | 10.019 1.52× |
| multi-dump-p8 | 2.651 | 0.377† | 0.323† |
| multi-restore-p8 | 9.741 | 6.834 1.43× | 6.882 1.42× |

## es717-secure

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 4.297 | 2.384 1.80× | 2.168 1.98× |
| restore-none | 17.355 | 10.385 1.67× | 10.757 1.61× |
| dump-gzip | 13.322 | 2.046 6.51× | 1.581 8.43× |
| restore-gzip | 17.507 | 10.479 1.67× | 10.650 1.64× |
| dump-zstd | — | 2.123 | 2.134 0.99× vs 1.4.0 |
| restore-zstd | — | 10.457 | 10.985 0.95× vs 1.4.0 |
| copy | 17.540 | 11.067 1.58× | 11.591 1.51× |
| dump-scroll-s1 | — | 2.143 | 2.099 1.02× vs 1.4.0 |
| dump-pit-s1 | — | 2.313 | 2.314 1.00× vs 1.4.0 |
| dump-scroll-s2 | — | 2.097 | 2.793 0.75× vs 1.4.0 |
| dump-pit-s2 | — | 1.259 | 1.120 1.12× vs 1.4.0 |
| dump-scroll-s4 | — | 1.187 | 1.666 0.71× vs 1.4.0 |
| dump-pit-s4 | — | 0.706 | 0.656 1.08× vs 1.4.0 |
| dump-scroll-s8 | — | 0.714 | 4.018 0.18× vs 1.4.0 |
| dump-pit-s8 | — | 0.457† | 0.424† |
| dump-split-none | 4.145 | 2.293 1.81× | 2.007 2.07× |
| restore-split-none | 22.116 | 12.183 1.82× | 12.297 1.80× |
| dump-split-gzip | 5.442 | 2.117 2.57× | 1.903 2.86× |
| restore-split-gzip | 22.119 | 12.178 1.82× | 12.031 1.84× |
| dump-split-zstd | — | 2.240 | 1.845 1.21× vs 1.4.0 |
| restore-split-zstd | — | 12.025 | 11.897 1.01× vs 1.4.0 |
| mapping-dump | 0.692 | 0.025† | 0.026† |
| mapping-restore | 0.821 | 0.069† | 0.073† |
| settings-dump | 0.706 | 0.024† | 0.025† |
| settings-restore | 0.867 | 0.182† | 0.192† |
| restore-norefresh | 13.877 | 10.063 1.38× | 10.376 1.34× |
| copy-norefresh | 13.991 | 10.841 1.29× | 11.169 1.25× |
| dump-small | 2.373 | 1.108 2.14× | 1.109 2.14× |
| restore-small | 10.924 | 6.253 1.75× | 6.414 1.70× |
| dump-big | 4.421 | 1.628 2.72× | 1.839 2.40× |
| restore-big | 9.495 | 5.452 1.74× | 5.564 1.71× |
| dump-edge | — | 3.456 | 3.502 |
| restore-edge | — | 4.402 | 4.410 |
| multi-dump-p1 | 16.358 | 2.746 5.96× | 2.816 5.81× |
| multi-restore-p1 | 46.530 | 25.979 1.79× | 26.341 1.77× |
| multi-dump-p4 | 4.777 | 0.728 6.56× | 0.682 7.00× |
| multi-restore-p4 | 15.433 | 10.204 1.51× | 10.178 1.52× |
| multi-dump-p8 | 2.889 | 0.407† | 0.388† |
| multi-restore-p8 | 9.755 | 6.891 1.42× | 7.052 1.38× |

## elasticsearch8-plain

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 3.779 | 1.896 1.99× | 1.899 1.99× |
| restore-none | 15.239 | 9.055 1.68× | 9.012 1.69× |
| dump-gzip | 13.288 | 1.762 7.54× | 1.851 7.18× |
| restore-gzip | 15.176 | 8.629 1.76× | 8.860 1.71× |
| dump-zstd | — | 1.825 | 1.868 0.98× vs 1.4.0 |
| restore-zstd | — | 8.837 | 8.953 0.99× vs 1.4.0 |
| copy | 15.047 | 9.375 1.61× | 9.407 1.60× |
| dump-scroll-s1 | — | 1.851 | 1.796 1.03× vs 1.4.0 |
| dump-pit-s1 | — | 2.172 | 2.137 1.02× vs 1.4.0 |
| dump-scroll-s2 | — | 1.938 | 1.822 1.06× vs 1.4.0 |
| dump-pit-s2 | — | 1.122 | 1.142 0.98× vs 1.4.0 |
| dump-scroll-s4 | — | 1.022 | 1.022 1.00× vs 1.4.0 |
| dump-pit-s4 | — | 0.618 | 0.628 0.98× vs 1.4.0 |
| dump-scroll-s8 | — | 0.601 | 0.605 0.99× vs 1.4.0 |
| dump-pit-s8 | — | 0.369† | 0.388† |
| dump-split-none | 3.677 | 1.863 1.97× | 1.828 2.01× |
| restore-split-none | 18.719 | 9.485 1.97× | 9.779 1.91× |
| dump-split-gzip | 4.907 | 1.855 2.65× | 1.804 2.72× |
| restore-split-gzip | 18.604 | 9.637 1.93× | 9.676 1.92× |
| dump-split-zstd | — | 1.848 | 1.747 1.06× vs 1.4.0 |
| restore-split-zstd | — | 9.661 | 9.657 1.00× vs 1.4.0 |
| mapping-dump | 0.675 | 0.024† | 0.025† |
| mapping-restore | 0.781 | 0.067† | 0.072† |
| settings-dump | 0.683 | 0.024† | 0.025† |
| settings-restore | 0.896 | 0.223† | 0.233† |
| restore-norefresh | 11.774 | 8.422 1.40× | 8.572 1.37× |
| copy-norefresh | 12.156 | 9.035 1.35× | 9.085 1.34× |
| dump-small | 2.178 | 0.939 2.32× | 0.895 2.43× |
| restore-small | 9.713 | 5.334 1.82× | 5.877 1.65× |
| dump-big | 3.738 | 0.847 4.41× | 0.898 4.16× |
| restore-big | 6.847 | 3.284 2.08× | 3.420 2.00× |
| dump-edge | — | 2.567 | 2.547 |
| restore-edge | — | 2.694 | 2.678 |
| multi-dump-p1 | 15.202 | 2.085 7.29× | 2.039 7.46× |
| multi-restore-p1 | 46.069 | 26.314 1.75× | 26.448 1.74× |
| multi-dump-p4 | 4.470 | 0.578 7.73× | 0.563 7.94× |
| multi-restore-p4 | 14.056 | 9.126 1.54× | 9.245 1.52× |
| multi-dump-p8 | 2.731 | 0.326† | 0.354† |
| multi-restore-p8 | 8.807 | 7.395 1.19× | 7.290 1.21× |

## elasticsearch8-secure

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 4.304 | 2.327 1.85× | 2.298 1.87× |
| restore-none | 16.257 | 9.762 1.67× | 9.821 1.66× |
| dump-gzip | 13.114 | 2.120 6.19× | 2.169 6.05× |
| restore-gzip | 16.016 | 9.743 1.64× | 9.629 1.66× |
| dump-zstd | — | 2.061 | 2.260 0.91× vs 1.4.0 |
| restore-zstd | — | 9.876 | 9.766 1.01× vs 1.4.0 |
| copy | 16.088 | 10.195 1.58× | 10.131 1.59× |
| dump-scroll-s1 | — | 2.151 | 2.257 0.95× vs 1.4.0 |
| dump-pit-s1 | — | 2.413 | 2.712 0.89× vs 1.4.0 |
| dump-scroll-s2 | — | 2.089 | 2.024 1.03× vs 1.4.0 |
| dump-pit-s2 | — | 1.251 | 1.340 0.93× vs 1.4.0 |
| dump-scroll-s4 | — | 1.130 | 1.105 1.02× vs 1.4.0 |
| dump-pit-s4 | — | 0.702 | 0.708 0.99× vs 1.4.0 |
| dump-scroll-s8 | — | 0.688 | 0.646 1.07× vs 1.4.0 |
| dump-pit-s8 | — | 0.431† | 0.435† |
| dump-split-none | 4.125 | 2.048 2.01× | 2.188 1.89× |
| restore-split-none | 19.725 | 10.331 1.91× | 10.201 1.93× |
| dump-split-gzip | 5.223 | 2.189 2.39× | 2.122 2.46× |
| restore-split-gzip | 19.965 | 10.266 1.94× | 10.104 1.98× |
| dump-split-zstd | — | 2.193 | 2.073 1.06× vs 1.4.0 |
| restore-split-zstd | — | 10.380 | 10.267 1.01× vs 1.4.0 |
| mapping-dump | 0.693 | 0.025† | 0.026† |
| mapping-restore | 0.808 | 0.070† | 0.076† |
| settings-dump | 0.698 | 0.024† | 0.026† |
| settings-restore | 0.922 | 0.223† | 0.236† |
| restore-norefresh | 12.753 | 9.281 1.37× | 9.140 1.40× |
| copy-norefresh | 13.055 | 9.978 1.31× | 9.631 1.36× |
| dump-small | 2.396 | 1.068 2.24× | 1.153 2.08× |
| restore-small | 10.745 | 5.958 1.80× | 5.754 1.87× |
| dump-big | 4.148 | 1.127 3.68× | 1.189 3.49× |
| restore-big | 7.515 | 3.731 2.01× | 3.446 2.18× |
| dump-edge | — | 3.010 | 2.961 |
| restore-edge | — | 3.174 | 3.118 |
| multi-dump-p1 | 16.226 | 2.495 6.50× | 2.540 6.39× |
| multi-restore-p1 | 47.046 | 27.179 1.73× | 27.071 1.74× |
| multi-dump-p4 | 4.730 | 0.627 7.54× | 0.648 7.30× |
| multi-restore-p4 | 14.705 | 9.284 1.58× | 9.569 1.54× |
| multi-dump-p8 | 2.817 | 0.390† | 0.382† |
| multi-restore-p8 | 8.887 | 7.491 1.19× | 7.533 1.18× |

## es819-plain

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 3.844 | 2.003 1.92× | 1.916 2.01× |
| restore-none | 17.438 | 10.141 1.72× | 10.313 1.69× |
| dump-gzip | 13.072 | 1.875 6.97× | 1.798 7.27× |
| restore-gzip | 17.463 | 10.081 1.73× | 10.120 1.73× |
| dump-zstd | — | 1.838 | 1.653 1.11× vs 1.4.0 |
| restore-zstd | — | 9.826 | 10.318 0.95× vs 1.4.0 |
| copy | 18.291 | 10.639 1.72× | 10.731 1.70× |
| dump-scroll-s1 | — | 1.964 | 1.892 1.04× vs 1.4.0 |
| dump-pit-s1 | — | 2.309 | 2.240 1.03× vs 1.4.0 |
| dump-scroll-s2 | — | 1.930 | 1.879 1.03× vs 1.4.0 |
| dump-pit-s2 | — | 1.234 | 1.210 1.02× vs 1.4.0 |
| dump-scroll-s4 | — | 1.048 | 1.017 1.03× vs 1.4.0 |
| dump-pit-s4 | — | 0.687 | 0.650 1.06× vs 1.4.0 |
| dump-scroll-s8 | — | 0.641 | 0.623 1.03× vs 1.4.0 |
| dump-pit-s8 | — | 0.405† | 0.366† |
| dump-split-none | 3.887 | 1.982 1.96× | 1.919 2.03× |
| restore-split-none | 21.718 | 10.637 2.04× | 10.405 2.09× |
| dump-split-gzip | 4.995 | 1.965 2.54× | 1.895 2.64× |
| restore-split-gzip | 21.446 | 10.574 2.03× | 10.429 2.06× |
| dump-split-zstd | — | 1.994 | 1.931 1.03× vs 1.4.0 |
| restore-split-zstd | — | 10.461 | 10.424 1.00× vs 1.4.0 |
| mapping-dump | 0.687 | 0.024† | 0.024† |
| mapping-restore | 0.799 | 0.079† | 0.074† |
| settings-dump | 0.679 | 0.024† | 0.025† |
| settings-restore | 0.921 | 0.257† | 0.252† |
| restore-norefresh | 13.696 | 10.226 1.34× | 9.629 1.42× |
| copy-norefresh | 14.013 | 10.661 1.31× | 10.370 1.35× |
| dump-small | 2.376 | 1.101 2.16× | 1.018 2.33× |
| restore-small | 11.879 | 6.930 1.71× | 6.607 1.80× |
| dump-big | 3.689 | 0.867 4.25× | 0.877 4.21× |
| restore-big | 7.069 | 3.254 2.17× | 3.275 2.16× |
| dump-edge | — | 2.086 | 2.206 |
| restore-edge | — | 2.538 | 2.512 |
| multi-dump-p1 | 15.106 | 2.031 7.44× | 1.995 7.57× |
| multi-restore-p1 | 45.636 | 26.077 1.75× | 25.596 1.78× |
| multi-dump-p4 | 4.389 | 0.567 7.74× | 0.558 7.87× |
| multi-restore-p4 | 14.064 | 8.877 1.58× | 8.839 1.59× |
| multi-dump-p8 | 2.659 | 0.326† | 0.322† |
| multi-restore-p8 | 8.858 | 7.170 1.24× | 7.327 1.21× |

## es819-secure

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 4.242 | 2.283 1.86× | 2.199 1.93× |
| restore-none | 17.991 | 10.629 1.69× | 10.788 1.67× |
| dump-gzip | 13.093 | 2.185 5.99× | 2.265 5.78× |
| restore-gzip | 18.084 | 10.326 1.75× | 10.448 1.73× |
| dump-zstd | — | 2.209 | 2.227 0.99× vs 1.4.0 |
| restore-zstd | — | 10.413 | 10.544 0.99× vs 1.4.0 |
| copy | 18.363 | 11.141 1.65× | 11.076 1.66× |
| dump-scroll-s1 | — | 2.199 | 2.214 0.99× vs 1.4.0 |
| dump-pit-s1 | — | 2.621 | 2.610 1.00× vs 1.4.0 |
| dump-scroll-s2 | — | 2.082 | 2.017 1.03× vs 1.4.0 |
| dump-pit-s2 | — | 1.371 | 1.384 0.99× vs 1.4.0 |
| dump-scroll-s4 | — | 1.088 | 1.123 0.97× vs 1.4.0 |
| dump-pit-s4 | — | 0.723 | 0.749 0.97× vs 1.4.0 |
| dump-scroll-s8 | — | 0.688 | 0.660 1.04× vs 1.4.0 |
| dump-pit-s8 | — | 0.451† | 0.422† |
| dump-split-none | 4.100 | 2.232 1.84× | 2.271 1.81× |
| restore-split-none | 21.278 | 10.523 2.02× | 10.901 1.95× |
| dump-split-gzip | 5.152 | 2.068 2.49× | 2.275 2.26× |
| restore-split-gzip | 20.953 | 10.466 2.00× | 10.767 1.95× |
| dump-split-zstd | — | 2.204 | 2.151 1.02× vs 1.4.0 |
| restore-split-zstd | — | 10.459 | 10.393 1.01× vs 1.4.0 |
| mapping-dump | 0.720 | 0.025† | 0.026† |
| mapping-restore | 0.906 | 0.114† | 0.120† |
| settings-dump | 0.700 | 0.024† | 0.027† |
| settings-restore | 1.056 | 0.365† | 0.381† |
| restore-norefresh | 13.678 | 9.941 1.38× | 9.939 1.38× |
| copy-norefresh | 13.997 | 10.558 1.33× | 10.489 1.33× |
| dump-small | 2.451 | 1.128 2.17× | 1.168 2.10× |
| restore-small | 11.871 | 6.779 1.75× | 6.617 1.79× |
| dump-big | 4.024 | 1.038 3.88× | 1.111 3.62× |
| restore-big | 7.611 | 3.566 2.13× | 3.388 2.25× |
| dump-edge | — | 2.638 | 2.528 |
| restore-edge | — | 2.962 | 2.849 |
| multi-dump-p1 | 15.941 | 2.345 6.80× | 2.461 6.48× |
| multi-restore-p1 | 49.683 | 28.267 1.76× | 27.928 1.78× |
| multi-dump-p4 | 4.693 | 0.617 7.61× | 0.639 7.34× |
| multi-restore-p4 | 15.928 | 10.137 1.57× | 10.282 1.55× |
| multi-dump-p8 | 2.867 | 0.385† | 0.360† |
| multi-restore-p8 | 10.015 | 8.458 1.18× | 7.900 1.27× |

## elasticsearch-plain

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 4.069 | 2.061 1.97× | 2.015 2.02× |
| restore-none | 18.044 | 10.482 1.72× | 10.055 1.79× |
| dump-gzip | 13.272 | 1.913 6.94× | 1.859 7.14× |
| restore-gzip | 18.427 | 10.637 1.73× | 10.418 1.77× |
| dump-zstd | — | 2.066 | 2.059 1.00× vs 1.4.0 |
| restore-zstd | — | 10.243 | 10.586 0.97× vs 1.4.0 |
| copy | 18.732 | 11.088 1.69× | 10.767 1.74× |
| dump-scroll-s1 | — | 1.956 | 1.997 0.98× vs 1.4.0 |
| dump-pit-s1 | — | 2.262 | 2.273 1.00× vs 1.4.0 |
| dump-scroll-s2 | — | 1.921 | 1.862 1.03× vs 1.4.0 |
| dump-pit-s2 | — | 1.186 | 1.211 0.98× vs 1.4.0 |
| dump-scroll-s4 | — | 1.048 | 1.060 0.99× vs 1.4.0 |
| dump-pit-s4 | — | 0.669 | 0.636 1.05× vs 1.4.0 |
| dump-scroll-s8 | — | 0.632 | 0.594 1.06× vs 1.4.0 |
| dump-pit-s8 | — | 0.412† | 0.402† |
| dump-split-none | 3.922 | 1.923 2.04× | 1.992 1.97× |
| restore-split-none | 21.876 | 10.816 2.02× | 10.598 2.06× |
| dump-split-gzip | 4.930 | 1.922 2.57× | 1.924 2.56× |
| restore-split-gzip | 21.705 | 10.743 2.02× | 10.561 2.06× |
| dump-split-zstd | — | 2.001 | 2.004 1.00× vs 1.4.0 |
| restore-split-zstd | — | 10.458 | 10.434 1.00× vs 1.4.0 |
| mapping-dump | 0.676 | 0.025† | 0.025† |
| mapping-restore | 0.803 | 0.069† | 0.073† |
| settings-dump | 0.666 | 0.024† | 0.025† |
| settings-restore | 0.906 | 0.232† | 0.242† |
| restore-norefresh | 14.312 | 9.975 1.43× | 9.940 1.44× |
| copy-norefresh | 14.316 | 10.644 1.34× | 10.533 1.36× |
| dump-small | 2.620 | 1.190 2.20× | 1.085 2.41× |
| restore-small | 10.752 | 5.881 1.83× | 5.663 1.90× |
| dump-big | 3.864 | 0.943 4.10× | 0.895 4.32× |
| restore-big | 7.479 | 3.538 2.11× | 3.542 2.11× |
| dump-edge | — | 2.371 | 2.216 |
| restore-edge | — | 2.809 | 2.756 |
| multi-dump-p1 | 15.051 | 2.521 5.97× | 1.980 7.60× |
| multi-restore-p1 | 47.886 | 26.994 1.77× | 26.254 1.82× |
| multi-dump-p4 | 4.501 | 0.654 6.88× | 0.562 8.01× |
| multi-restore-p4 | 14.406 | 9.238 1.56× | 9.291 1.55× |
| multi-dump-p8 | 2.620 | 0.365† | 0.324† |
| multi-restore-p8 | 8.783 | 5.783 1.52× | 7.498 1.17× |

## elasticsearch-secure

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 4.514 | 2.372 1.90× | 2.302 1.96× |
| restore-none | 18.622 | 11.318 1.65× | 11.111 1.68× |
| dump-gzip | 13.996 | 2.291 6.11× | 2.315 6.05× |
| restore-gzip | 19.046 | 11.074 1.72× | 11.500 1.66× |
| dump-zstd | — | 2.180 | 2.352 0.93× vs 1.4.0 |
| restore-zstd | — | 10.905 | 11.285 0.97× vs 1.4.0 |
| copy | 19.095 | 11.687 1.63× | 11.910 1.60× |
| dump-scroll-s1 | — | 2.306 | 2.321 0.99× vs 1.4.0 |
| dump-pit-s1 | — | 2.461 | 2.660 0.93× vs 1.4.0 |
| dump-scroll-s2 | — | 2.061 | 2.077 0.99× vs 1.4.0 |
| dump-pit-s2 | — | 1.385 | 1.353 1.02× vs 1.4.0 |
| dump-scroll-s4 | — | 1.134 | 1.182 0.96× vs 1.4.0 |
| dump-pit-s4 | — | 0.741 | 0.740 1.00× vs 1.4.0 |
| dump-scroll-s8 | — | 0.680 | 0.672 1.01× vs 1.4.0 |
| dump-pit-s8 | — | 0.449† | 0.454† |
| dump-split-none | 4.210 | 2.313 1.82× | 2.312 1.82× |
| restore-split-none | 21.928 | 11.327 1.94× | 11.804 1.86× |
| dump-split-gzip | 5.279 | 2.196 2.40× | 2.281 2.31× |
| restore-split-gzip | 21.980 | 11.113 1.98× | 11.847 1.86× |
| dump-split-zstd | — | 2.344 | 2.290 1.02× vs 1.4.0 |
| restore-split-zstd | — | 11.082 | 11.721 0.95× vs 1.4.0 |
| mapping-dump | 0.711 | 0.026† | 0.026† |
| mapping-restore | 0.912 | 0.120† | 0.120† |
| settings-dump | 0.700 | 0.025† | 0.025† |
| settings-restore | 1.068 | 0.369† | 0.386† |
| restore-norefresh | 14.268 | 10.568 1.35× | 10.947 1.30× |
| copy-norefresh | 14.518 | 11.079 1.31× | 11.717 1.24× |
| dump-small | 2.561 | 1.182 2.17× | 1.237 2.07× |
| restore-small | 10.824 | 5.866 1.85× | 5.684 1.90× |
| dump-big | 4.037 | 1.129 3.58× | 1.075 3.76× |
| restore-big | 7.601 | 3.943 1.93× | 3.762 2.02× |
| dump-edge | — | 2.642 | 2.496 |
| restore-edge | — | 3.287 | 3.234 |
| multi-dump-p1 | 16.170 | 2.534 6.38× | 2.448 6.61× |
| multi-restore-p1 | 50.220 | 29.985 1.67× | 30.028 1.67× |
| multi-dump-p4 | 4.820 | 0.653 7.38× | 0.635 7.59× |
| multi-restore-p4 | 15.712 | 10.477 1.50× | 10.650 1.48× |
| multi-dump-p8 | 2.875 | 0.381† | 0.376† |
| multi-restore-p8 | 9.509 | 8.757 1.09× | 8.642 1.10× |

## os13-plain

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 3.765 | 1.781 2.11× | 1.840 2.05× |
| restore-none | 16.632 | 10.075 1.65× | 10.104 1.65× |
| dump-gzip | 13.527 | 1.707 7.92× | 1.817 7.44× |
| restore-gzip | 16.687 | 9.892 1.69× | 10.543 1.58× |
| dump-zstd | — | 1.848 | 1.776 1.04× vs 1.4.0 |
| restore-zstd | — | 10.024 | 10.373 0.97× vs 1.4.0 |
| copy | 16.635 | 10.408 1.60× | 10.422 1.60× |
| dump-scroll-s1 | — | 1.711 | 1.889 0.91× vs 1.4.0 |
| dump-pit-s1 | — | SKIP | SKIP |
| dump-scroll-s2 | — | 1.948 | 1.926 1.01× vs 1.4.0 |
| dump-pit-s2 | — | SKIP | SKIP |
| dump-scroll-s4 | — | 1.082 | 1.024 1.06× vs 1.4.0 |
| dump-pit-s4 | — | SKIP | SKIP |
| dump-scroll-s8 | — | 0.652 | 0.653 1.00× vs 1.4.0 |
| dump-pit-s8 | — | SKIP | SKIP |
| dump-split-none | 3.770 | 1.773 2.13× | 1.746 2.16× |
| restore-split-none | 20.151 | 10.822 1.86× | 10.857 1.86× |
| dump-split-gzip | 5.029 | 1.653 3.04× | 1.848 2.72× |
| restore-split-gzip | 20.348 | 10.851 1.88× | 11.070 1.84× |
| dump-split-zstd | — | 1.651 | 1.921 0.86× vs 1.4.0 |
| restore-split-zstd | — | 10.860 | 10.824 1.00× vs 1.4.0 |
| mapping-dump | 0.688 | 0.025† | 0.028† |
| mapping-restore | 0.787 | 0.062† | 0.074† |
| settings-dump | 0.669 | 0.023† | 0.029† |
| settings-restore | 0.859 | 0.183† | 0.212† |
| restore-norefresh | 13.033 | 9.658 1.35× | 9.431 1.38× |
| copy-norefresh | 13.349 | 10.270 1.30× | 10.209 1.31× |
| dump-small | 2.211 | 0.950 2.33× | 0.975 2.27× |
| restore-small | 10.112 | 5.826 1.74× | 6.004 1.68× |
| dump-big | 3.877 | 0.985 3.94× | 1.076 3.60× |
| restore-big | 8.683 | 5.066 1.71× | 5.358 1.62× |
| dump-edge | — | 2.810 | 2.879 |
| restore-edge | — | 3.673 | 4.075 |
| multi-dump-p1 | 15.248 | 2.057 7.41× | 2.166 7.04× |
| multi-restore-p1 | 40.546 | 21.668 1.87× | 22.085 1.84× |
| multi-dump-p4 | 4.552 | 0.588 7.74× | 0.597 7.62× |
| multi-restore-p4 | 12.671 | 7.275 1.74× | 7.513 1.69× |
| multi-dump-p8 | 2.730 | 0.331† | 0.338† |
| multi-restore-p8 | 7.897 | 5.018 1.57× | 4.993 1.58× |

## os13-secure

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 4.157 | 2.366 1.76× | 2.339 1.78× |
| restore-none | 20.560 | 13.905 1.48× | 13.061 1.57× |
| dump-gzip | 15.784 | 2.053 7.69× | 1.779 8.87× |
| restore-gzip | 20.523 | 13.855 1.48× | 12.368 1.66× |
| dump-zstd | — | 2.018 | 2.142 0.94× vs 1.4.0 |
| restore-zstd | — | 12.606 | 12.208 1.03× vs 1.4.0 |
| copy | 20.531 | 14.734 1.39× | 12.742 1.61× |
| dump-scroll-s1 | — | 2.052 | 2.028 1.01× vs 1.4.0 |
| dump-pit-s1 | — | SKIP | SKIP |
| dump-scroll-s2 | — | 2.777 | 2.870 0.97× vs 1.4.0 |
| dump-pit-s2 | — | SKIP | SKIP |
| dump-scroll-s4 | — | 1.620 | 1.680 0.96× vs 1.4.0 |
| dump-pit-s4 | — | SKIP | SKIP |
| dump-scroll-s8 | — | 1.498 | 1.720 0.87× vs 1.4.0 |
| dump-pit-s8 | — | SKIP | SKIP |
| dump-split-none | 4.180 | 2.180 1.92× | 1.996 2.09× |
| restore-split-none | 24.801 | 14.384 1.72× | 12.395 2.00× |
| dump-split-gzip | 5.460 | 1.966 2.78× | 2.083 2.62× |
| restore-split-gzip | 24.805 | 13.613 1.82× | 12.560 1.97× |
| dump-split-zstd | — | 2.136 | 2.108 1.01× vs 1.4.0 |
| restore-split-zstd | — | 12.480 | 12.310 1.01× vs 1.4.0 |
| mapping-dump | 0.715 | 0.027† | 0.026† |
| mapping-restore | 0.861 | 0.089† | 0.088† |
| settings-dump | 0.703 | 0.026† | 0.026† |
| settings-restore | 0.919 | 0.225† | 0.229† |
| restore-norefresh | 14.580 | 10.973 1.33× | 11.577 1.26× |
| copy-norefresh | 14.677 | 11.455 1.28× | 11.575 1.27× |
| dump-small | 2.439 | 1.153 2.12× | 1.172 2.08× |
| restore-small | 12.421 | 7.734 1.61× | 6.588 1.89× |
| dump-big | 4.724 | 1.872 2.52× | 2.131 2.22× |
| restore-big | 10.037 | 5.930 1.69× | 5.974 1.68× |
| dump-edge | — | 4.130 | 4.216 |
| restore-edge | — | 4.675 | 5.041 |
| multi-dump-p1 | 16.624 | 3.020 5.50× | 2.990 5.56× |
| multi-restore-p1 | 44.864 | 23.618 1.90× | 23.675 1.89× |
| multi-dump-p4 | 4.956 | 0.742 6.68× | 0.782 6.34× |
| multi-restore-p4 | 13.754 | 8.121 1.69× | 8.701 1.58× |
| multi-dump-p8 | 2.922 | 0.433† | 0.439† |
| multi-restore-p8 | 8.851 | 5.804 1.52× | 5.821 1.52× |

## os2-plain

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 3.746 | 1.900 1.97× | 1.865 2.01× |
| restore-none | 18.755 | 10.558 1.78× | 10.912 1.72× |
| dump-gzip | 13.126 | 1.636 8.02× | 1.771 7.41× |
| restore-gzip | 18.630 | 10.558 1.76× | 10.993 1.69× |
| dump-zstd | — | 1.665 | 1.712 0.97× vs 1.4.0 |
| restore-zstd | — | 10.276 | 10.907 0.94× vs 1.4.0 |
| copy | 20.199 | 10.931 1.85× | 12.268 1.65× |
| dump-scroll-s1 | — | 1.763 | 1.868 0.94× vs 1.4.0 |
| dump-pit-s1 | — | 2.244 | 2.375 0.94× vs 1.4.0 |
| dump-scroll-s2 | — | 1.976 | 1.973 1.00× vs 1.4.0 |
| dump-pit-s2 | — | 2.505 | 2.511 1.00× vs 1.4.0 |
| dump-scroll-s4 | — | 1.075 | 1.074 1.00× vs 1.4.0 |
| dump-pit-s4 | — | 1.326 | 1.372 0.97× vs 1.4.0 |
| dump-scroll-s8 | — | 0.649 | 0.657 0.99× vs 1.4.0 |
| dump-pit-s8 | — | 0.840 | 0.807 1.04× vs 1.4.0 |
| dump-split-none | 3.876 | 1.779 2.18× | 1.778 2.18× |
| restore-split-none | 22.840 | 10.983 2.08× | 11.243 2.03× |
| dump-split-gzip | 5.075 | 1.650 3.08× | 2.011 2.52× |
| restore-split-gzip | 22.552 | 11.249 2.00× | 11.277 2.00× |
| dump-split-zstd | — | 1.757 | 1.860 0.94× vs 1.4.0 |
| restore-split-zstd | — | 11.759 | 11.342 1.04× vs 1.4.0 |
| mapping-dump | 0.688 | 0.028† | 0.026† |
| mapping-restore | 0.822 | 0.086† | 0.093† |
| settings-dump | 0.669 | 0.025† | 0.026† |
| settings-restore | 0.901 | 0.230† | 0.229† |
| restore-norefresh | 13.902 | 10.134 1.37× | 10.611 1.31× |
| copy-norefresh | 13.799 | 10.751 1.28× | 11.540 1.20× |
| dump-small | 2.207 | 1.051 2.10× | 1.062 2.08× |
| restore-small | 10.989 | 6.352 1.73× | 6.295 1.75× |
| dump-big | 3.973 | 0.940 4.23× | 1.047 3.79× |
| restore-big | 6.655 | 3.158 2.11× | 3.341 1.99× |
| dump-edge | — | 2.352 | 2.687 |
| restore-edge | — | 2.838 | 2.966 |
| multi-dump-p1 | 15.227 | 2.321 6.56× | 2.631 5.79× |
| multi-restore-p1 | 40.388 | 20.736 1.95× | 20.929 1.93× |
| multi-dump-p4 | 4.504 | 0.675 6.67× | 0.676 6.66× |
| multi-restore-p4 | 12.340 | 6.913 1.79× | 7.302 1.69× |
| multi-dump-p8 | 2.664 | 0.351† | 0.375† |
| multi-restore-p8 | 7.792 | 4.788 1.63× | 4.979 1.56× |

## os2-secure

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 4.089 | 1.981 2.06× | 2.541 1.61× |
| restore-none | 24.068 | 14.082 1.71× | 13.580 1.77× |
| dump-gzip | 13.337 | 2.061 6.47× | 2.176 6.13× |
| restore-gzip | 23.622 | 14.407 1.64× | 13.079 1.81× |
| dump-zstd | — | 2.250 | 2.244 1.00× vs 1.4.0 |
| restore-zstd | — | 13.333 | 12.931 1.03× vs 1.4.0 |
| copy | 22.301 | 14.900 1.50× | 12.959 1.72× |
| dump-scroll-s1 | — | 2.160 | 2.133 1.01× vs 1.4.0 |
| dump-pit-s1 | — | 2.515 | 2.411 1.04× vs 1.4.0 |
| dump-scroll-s2 | — | 2.257 | 2.277 0.99× vs 1.4.0 |
| dump-pit-s2 | — | 2.820 | 2.960 0.95× vs 1.4.0 |
| dump-scroll-s4 | — | 1.260 | 1.211 1.04× vs 1.4.0 |
| dump-pit-s4 | — | 1.633 | 1.518 1.08× vs 1.4.0 |
| dump-scroll-s8 | — | 0.788 | 0.809 0.97× vs 1.4.0 |
| dump-pit-s8 | — | 1.054 | 1.013 1.04× vs 1.4.0 |
| dump-split-none | 4.132 | 2.288 1.81× | 2.279 1.81× |
| restore-split-none | 26.594 | 14.627 1.82× | 13.399 1.98× |
| dump-split-gzip | 5.476 | 2.342 2.34× | 2.151 2.55× |
| restore-split-gzip | 25.814 | 14.439 1.79× | 13.153 1.96× |
| dump-split-zstd | — | 2.175 | 2.102 1.03× vs 1.4.0 |
| restore-split-zstd | — | 13.861 | 13.350 1.04× vs 1.4.0 |
| mapping-dump | 0.714 | 0.027† | 0.027† |
| mapping-restore | 0.903 | 0.112† | 0.108† |
| settings-dump | 0.711 | 0.025† | 0.027† |
| settings-restore | 0.968 | 0.266† | 0.263† |
| restore-norefresh | 16.389 | 11.510 1.42× | 12.600 1.30× |
| copy-norefresh | 16.013 | 12.036 1.33× | 12.326 1.30× |
| dump-small | 2.637 | 1.183 2.23× | 1.242 2.12× |
| restore-small | 13.363 | 8.122 1.65× | 7.207 1.85× |
| dump-big | 4.761 | 1.735 2.74× | 1.765 2.70× |
| restore-big | 7.844 | 3.954 1.98× | 3.625 2.16× |
| dump-edge | — | 3.593 | 3.439 |
| restore-edge | — | 6.283 | 7.449 |
| multi-dump-p1 | 16.280 | 3.246 5.02× | 2.725 5.97× |
| multi-restore-p1 | 43.623 | 22.975 1.90× | 22.857 1.91× |
| multi-dump-p4 | 4.804 | 0.795 6.04× | 0.705 6.81× |
| multi-restore-p4 | 13.241 | 7.925 1.67× | 7.881 1.68× |
| multi-dump-p8 | 2.822 | 0.481† | 0.372† |
| multi-restore-p8 | 8.379 | 5.484 1.53× | 5.431 1.54× |

## os3-plain

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 3.622 | 1.679 2.16× | 1.662 2.18× |
| restore-none | 20.984 | 12.626 1.66× | 12.662 1.66× |
| dump-gzip | 13.175 | 1.547 8.52× | 1.510 8.73× |
| restore-gzip | 19.643 | 11.712 1.68× | 12.084 1.63× |
| dump-zstd | — | 1.547 | 1.440 1.07× vs 1.4.0 |
| restore-zstd | — | 12.202 | 11.662 1.05× vs 1.4.0 |
| copy | 21.319 | 13.714 1.55× | 12.194 1.75× |
| dump-scroll-s1 | — | 1.602 | 1.451 1.10× vs 1.4.0 |
| dump-pit-s1 | — | 2.130 | 2.842 0.75× vs 1.4.0 |
| dump-scroll-s2 | — | 2.252 | 2.603 0.87× vs 1.4.0 |
| dump-pit-s2 | — | 2.684 | 2.956 0.91× vs 1.4.0 |
| dump-scroll-s4 | — | 1.208 | 1.358 0.89× vs 1.4.0 |
| dump-pit-s4 | — | 1.420 | 1.562 0.91× vs 1.4.0 |
| dump-scroll-s8 | — | 0.721 | 0.695 1.04× vs 1.4.0 |
| dump-pit-s8 | — | 0.956 | 0.927 1.03× vs 1.4.0 |
| dump-split-none | 3.729 | 1.543 2.42× | 1.542 2.42× |
| restore-split-none | 26.883 | 13.082 2.05× | 11.487 2.34× |
| dump-split-gzip | 4.906 | 1.596 3.07× | 1.558 3.15× |
| restore-split-gzip | 24.471 | 12.931 1.89× | 11.435 2.14× |
| dump-split-zstd | — | 1.680 | 1.670 1.01× vs 1.4.0 |
| restore-split-zstd | — | 11.510 | 12.619 0.91× vs 1.4.0 |
| mapping-dump | 0.679 | 0.023† | 0.024† |
| mapping-restore | 0.822 | 0.079† | 0.081† |
| settings-dump | 0.678 | 0.023† | 0.025† |
| settings-restore | 0.897 | 0.207† | 0.222† |
| restore-norefresh | 14.069 | 10.407 1.35× | 10.513 1.34× |
| copy-norefresh | 14.648 | 11.195 1.31× | 10.905 1.34× |
| dump-small | 2.157 | 0.942 2.29× | 0.944 2.28× |
| restore-small | 12.573 | 6.390 1.97× | 6.074 2.07× |
| dump-big | 3.753 | 1.227 3.06× | 1.020 3.68× |
| restore-big | 6.926 | 3.275 2.11× | 3.445 2.01× |
| dump-edge | — | 3.043 | 2.475 |
| restore-edge | — | 3.469 | 2.635 |
| multi-dump-p1 | 15.159 | 2.144 7.07× | 2.257 6.72× |
| multi-restore-p1 | 41.219 | 20.997 1.96× | 20.875 1.97× |
| multi-dump-p4 | 4.400 | 0.566 7.77× | 0.599 7.35× |
| multi-restore-p4 | 12.545 | 7.168 1.75× | 7.922 1.58× |
| multi-dump-p8 | 2.673 | 0.337† | 0.612 4.37× |
| multi-restore-p8 | 7.764 | 4.913 1.58× | 4.910 1.58× |

## os3-secure

| Case | Node s | 1.4.0 | 1.5.0 |
|---|---:|---:|---:|
| dump-none | 3.962 | 1.933 2.05× | 1.987 1.99× |
| restore-none | 24.614 | 16.019 1.54× | 13.493 1.82× |
| dump-gzip | 13.345 | 1.978 6.75× | 1.905 7.01× |
| restore-gzip | 24.262 | 15.555 1.56× | 13.697 1.77× |
| dump-zstd | — | 2.014 | 1.880 1.07× vs 1.4.0 |
| restore-zstd | — | 14.176 | 14.259 0.99× vs 1.4.0 |
| copy | 24.357 | 15.649 1.56× | 14.128 1.72× |
| dump-scroll-s1 | — | 1.986 | 1.938 1.02× vs 1.4.0 |
| dump-pit-s1 | — | 2.464 | 2.369 1.04× vs 1.4.0 |
| dump-scroll-s2 | — | 2.238 | 2.382 0.94× vs 1.4.0 |
| dump-pit-s2 | — | 2.854 | 2.847 1.00× vs 1.4.0 |
| dump-scroll-s4 | — | 1.222 | 2.341 0.52× vs 1.4.0 |
| dump-pit-s4 | — | 1.462 | 1.740 0.84× vs 1.4.0 |
| dump-scroll-s8 | — | 0.738 | 0.920 0.80× vs 1.4.0 |
| dump-pit-s8 | — | 0.961 | 1.117 0.86× vs 1.4.0 |
| dump-split-none | 3.916 | 2.047 1.91× | 2.122 1.85× |
| restore-split-none | 27.374 | 14.015 1.95× | 13.782 1.99× |
| dump-split-gzip | 5.141 | 2.025 2.54× | 2.023 2.54× |
| restore-split-gzip | 28.279 | 15.645 1.81× | 14.632 1.93× |
| dump-split-zstd | — | 1.957 | 2.069 0.95× vs 1.4.0 |
| restore-split-zstd | — | 12.994 | 13.888 0.94× vs 1.4.0 |
| mapping-dump | 0.705 | 0.025† | 0.028† |
| mapping-restore | 0.894 | 0.105† | 0.117† |
| settings-dump | 0.700 | 0.026† | 0.029† |
| settings-restore | 0.964 | 0.260† | 0.268† |
| restore-norefresh | 17.229 | 12.554 1.37× | 13.562 1.27× |
| copy-norefresh | 15.311 | 12.857 1.19× | 13.380 1.14× |
| dump-small | 2.403 | 1.195 2.01× | 1.151 2.09× |
| restore-small | 15.015 | 8.174 1.84× | 7.387 2.03× |
| dump-big | 4.431 | 1.537 2.88× | 1.646 2.69× |
| restore-big | 7.812 | 4.116 1.90× | 3.982 1.96× |
| dump-edge | — | 3.433 | 4.020 |
| restore-edge | — | 3.138 | 4.222 |
| multi-dump-p1 | 16.071 | 2.601 6.18× | 2.914 5.52× |
| multi-restore-p1 | 44.083 | 23.310 1.89× | 23.842 1.85× |
| multi-dump-p4 | 4.802 | 0.663 7.24× | 0.747 6.43× |
| multi-restore-p4 | 23.354 | 7.921 2.95× | 8.242 2.83× |
| multi-dump-p8 | 2.793 | 0.619 4.51× | 0.692 4.04× |
| multi-restore-p8 | 8.322 | 5.076 1.64× | 5.521 1.51× |

## Suite B

56 operations per tool: 7 engines × 2 heaps × 2 datasets × dump and load. A dead node is not a time. A load that was not started after a failed dump is `NOT_RUN`, not a pass.

- Node 6.125.1: 24/56 passed, 16 FAIL, 16 NOT_RUN.
- 1.4.0 `--serverLimits=auto`: 54/56 passed, 1 node-down FAIL, 1 NOT_RUN.
- 1.5.0 `--serverLimits=auto`: 56/56 passed, 0 FAIL, 0 NOT_RUN.

1.4.0 failure: `es861/384m` dump `fat`. The node died during the scroll (connection refused after 10 retries; container exited). The load was not run. The same cell passed on 1.4.0 at 256m and on 1.5.0 at 384m. No `NO_BOOT`.

Node failures are digest mismatches with the node still alive, on `es710`, `os13`, `os2`, and `os3`, both heaps, both datasets. Those loads were not run. `es861`, `es819`, and `es912` Node cells passed.

## Suite C

Official ES 7.17.29, 4 GB heap, port 19242, one index `searchdump-relcmp-2m`, 2,000,000 documents, 2 primary shards, 0 replicas, force-merged to 1 segment, `--limit 10000`. No circuit breaker, so the heap was not raised to 8 GB. Mean of 2 measured runs. Every measured row has 2,000,000 lines. Sliced rows are sliced searchdump versus unsliced Node of the same search type.

| Mode | Node | 1.4.0 | 1.5.0 |
|---|---|---|---|
| scroll, unsliced | 52301 docs/s · 33.8 MiB/s · 1.00× wall · 1.00× CPU | 92915 docs/s · 60.3 MiB/s · 1.78× wall · 3.48× CPU (vs unsliced Node) | 90457 docs/s · 58.7 MiB/s · 1.73× wall · 3.56× CPU (vs unsliced Node) |
| PIT, unsliced | 51157 docs/s · 33.1 MiB/s · 1.00× wall · 1.00× CPU | 90806 docs/s · 60.6 MiB/s · 1.78× wall · 3.39× CPU (vs unsliced Node) | 86957 docs/s · 58.0 MiB/s · 1.70× wall · 3.29× CPU (vs unsliced Node) |
| scroll, 1 core | 48274 docs/s · 31.2 MiB/s · 1.00× wall · 1.00× CPU | 96642 docs/s · 62.7 MiB/s · 2.00× wall · 3.50× CPU (vs unsliced Node) | 91743 docs/s · 59.5 MiB/s · 1.90× wall · 3.40× CPU (vs unsliced Node) |
| PIT, 1 core | 48385 docs/s · 31.3 MiB/s · 1.00× wall · 1.00× CPU | 90621 docs/s · 60.4 MiB/s · 1.87× wall · 3.33× CPU (vs unsliced Node) | 90334 docs/s · 60.2 MiB/s · 1.87× wall · 3.36× CPU (vs unsliced Node) |
| scroll, 4 cores | 48990 docs/s · 31.7 MiB/s · 1.00× wall · 1.00× CPU | 89888 docs/s · 58.3 MiB/s · 1.83× wall · 3.66× CPU (vs unsliced Node) | 88810 docs/s · 57.6 MiB/s · 1.81× wall · 3.61× CPU (vs unsliced Node) |
| PIT, 4 cores | 49646 docs/s · 32.1 MiB/s · 1.00× wall · 1.00× CPU | 89847 docs/s · 59.9 MiB/s · 1.81× wall · 3.53× CPU (vs unsliced Node) | 90436 docs/s · 60.3 MiB/s · 1.82× wall · 3.53× CPU (vs unsliced Node) |
| scroll, --slices 2 | unsliced Node | 188501 docs/s · 122.3 MiB/s · 3.60× wall · 3.77× CPU (sliced vs unsliced Node) | 195027 docs/s · 126.5 MiB/s · 3.73× wall · 3.94× CPU (sliced vs unsliced Node) |
| PIT, --slices 16 | unsliced Node | 767754 docs/s · 512.0 MiB/s · 15.01× wall · 3.19× CPU (sliced vs unsliced Node) | 787402 docs/s · 525.1 MiB/s · 15.39× wall · 3.23× CPU (sliced vs unsliced Node) |

Timed argv was logged. Node rows used `elasticdump` 6.125.1. 1.4.0 rows used `bin14/searchdump`. 1.5.0 rows used `bin15/searchdump`. The stock script's `searchdump-rs` dispatch bug was not used: the recorded wrapper matches `searchdump-rs` to the Rust runner.


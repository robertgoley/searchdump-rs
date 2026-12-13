# Partial redo: 1.4.0 and 1.5.0 kvmsvr1 (2026-12-11)

Updated: 2026-12-11T19:31:16-05:00
Checkout: /work/build/elasticdump-rs-main @ 91da110fad10946642c0b7c7fe746bb233f2e8c9 (origin/main, detached).
Unpushed L5-020 remains at /work/build/elasticdump-rs-fork @ e04ccb5. Not merged. No commit and no push in this phase.
Protocol: project/plan/HANDOFF-PERF-1.4-1.5-kvmsvr1.md. This tree redoes the 2026-12-04 partial only.
Isolated podman graphroot: /var/tmp/relcmp-20261211/podman-root. Root session, so podman is not rootless.

Completed units:

```
A	es710-plain	14	0	3554
A	es710-plain	15	0	1774
B	1.4.0-es710	es710	0	296
B	1.5.0-es710	es710	0	275
B	node-es710	es710	0	148
A	es710-secure	14	0	4762
A	es710-secure	15	0	2651
A	es717-plain	14	0	3295
A	es717-plain	15	0	1740
A	es717-secure	14	0	3722
A	es717-secure	15	0	1939
```

Next: stopped before elasticsearch8-plain (partial redo complete)

Not in this redo: elasticsearch8 and the other 12 Suite A engines, full Suite B, Suite C.
STOP file: /var/tmp/relcmp-20261211/STOP

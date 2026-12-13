> **Pre-run plan, superseded.** Written during the partial redo, before Suite C ran. Suite C was run
> later with a recorded wrapper; the results are in [`README.md`](README.md) (headline) and
> [`REPORT.md`](REPORT.md) (Suite C), with the measured TSVs in [`suite-c/`](suite-c/).

# Suite C single-seed wrapper plan (not run)

Checked on `origin/main` `91da110` in `scripts/benchmark/compare-with-elasticdump.sh`.
Suite C is not part of this partial redo.

## What the script still cannot do

- `BENCH_REUSE_INDEX` and `BENCH_TOOLS` are absent.
- `BENCH_INDEX_NAME` without `BENCH_ALLOW_DELETE=1` refuses to delete a named index that already exists, then dies. A second invocation against the seeded index does not reuse it.
- Do not set `BENCH_ALLOW_DELETE=1` to get past that. That would delete the shared seed.
- `build_benchmark_variants` labels the Rust column `searchdump-rs`. `run_benchmark_round` dispatches only when `tool_name == searchdump`. `searchdump-rs` falls through to `run_elasticdump_entry`. That is the November Node-runner mis-dispatch, still present. A wrapper must not trust the stock dispatch.

## Wrapper to write later, outside this phase

1. Bring up official ES 7.17.29 on port `19242` from the isolated store. Heap 4 GB (8 GB only if the first seed hits a circuit breaker; record which). No container CPU cap.
2. Seed once, not timed, and do not delete afterwards:

   `BENCH_INDEX_NAME=searchdump-relcmp-2m BENCH_DOCS=2000000 BENCH_WARMUP_RUNS=0 BENCH_MEASURED_RUNS=0 BENCH_KEEP_ARTIFACTS=1`

   Use published `searchdump` only as the seeder if the script requires an `--rs-bin`. Confirm the timed command is not this seed.
3. After the index exists and is force-merged, do not call the stock script again. It will refuse the named index or, if delete is allowed, destroy the seed.
4. Time tools with a small wrapper that calls the same argv the script would, but selects the binary explicitly:
   - Node: `$NODE_ED_BIN/elasticdump`, unsliced scroll and PIT, then 1-core and 4-core pins (`taskset`).
   - 1.4.0 then 1.5.0: `$BIN14/searchdump` and `$BIN15/searchdump`, unsliced, then `--slices 2` scroll and `--slices 16` PIT with workers matched to slices and no pin.
   - Log the argv before each timed run so a Node binary cannot be recorded as Rust.
5. One untimed warm-up and the mean of two measured runs. Keep both walls. Label sliced rows `sliced vs unsliced Node`.
6. Do not reseed between tools. Do not delete `searchdump-relcmp-2m` when finished unless Robert says so.

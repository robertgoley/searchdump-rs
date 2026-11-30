#![no_main]
// N09 (1.5): what a child reports back: its `--statsFile` JSON and the end of its log (both
// written by a process the parent does not control): parsing and the counts never panic.
include!("multi_shim.rs");

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    for s in [stats::parse_stats_file(&text), stats::parse_total_writes(&text)]
        .into_iter()
        .flatten()
    {
        let _ = s.docs_read();
    }
});

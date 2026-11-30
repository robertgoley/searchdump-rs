#![no_main]
// N09 (1.5): the data-file names of a dump directory (`--direction load` classifies every file
// by name): never panics; a recognised name has a non-empty index and ends in its codec's suffix.
include!("multi_shim.rs");

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let Ok(name) = std::str::from_utf8(data) else {
        return;
    };
    let _ = formats::rs_named(name);
    if let Some((index, c, part)) = formats::parse_data_file(name) {
        assert!(!index.is_empty(), "{name:?}");
        assert!(name.ends_with(c.suffix()), "{name:?} {c:?}");
        assert!(name.starts_with(&index), "{name:?} {index:?}");
        if part.is_some() {
            assert!(name.contains(".split-"), "{name:?}");
        }
    }
});

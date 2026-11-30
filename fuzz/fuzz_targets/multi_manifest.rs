#![no_main]
// N09 (1.5): `multielasticdump.json` from a dump directory (an untrusted input of --direction
// load and --resume): parsing never panics, and what parses survives a save/load round trip.
include!("multi_shim.rs");

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let Ok(m) = serde_json::from_slice::<manifest::Manifest>(data) else {
        return;
    };
    let text = serde_json::to_vec_pretty(&m).expect("a parsed manifest serialises");
    let again: manifest::Manifest = serde_json::from_slice(&text).expect("and parses back");
    assert_eq!(again.indices, m.indices);
    assert_eq!(again.cluster, m.cluster);
    assert_eq!((again.layout, again.compression), (m.layout, m.compression));
    // what --direction load does with the names in it
    for (name, e) in &m.indices {
        for f in e.data_file.iter().chain(&e.data_parts) {
            let _ = formats::parse_data_file(f);
        }
        let _ = (name.len(), e.children.len());
    }
});

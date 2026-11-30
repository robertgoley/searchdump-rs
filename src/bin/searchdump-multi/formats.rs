//! N09 (1.5): searchdump-multi's on-disk formats that come back as untrusted input: the
//! manifest's enums and child references, and data-file names. Kept free of the rest of the
//! binary (only `crate::manifest::MANIFEST` besides clap and serde) so the fuzz targets
//! (`fuzz/fuzz_targets/multi_*.rs`) compile this very file, with `manifest.rs` and
//! `child/stats.rs`.

use clap::ValueEnum;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Layout {
    /// DIR/INDEX.* (oslogs.py layout)
    Flat,
    /// DIR/INDEX/INDEX.*
    Index,
    /// DIR/GROUP/INDEX.*, GROUP from the `group` named capture of --match (or its first group)
    Group,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Compression {
    Gzip,
    Zstd1,
    Zstd3,
    None,
}

impl Compression {
    pub(crate) fn suffix(self) -> &'static str {
        match self {
            Compression::Gzip => "json.gz",
            Compression::Zstd1 | Compression::Zstd3 => "json.zst",
            Compression::None => "json",
        }
    }
    pub(crate) fn flags(self) -> &'static [&'static str] {
        match self {
            Compression::Gzip => &["--fsCompress"],
            Compression::Zstd1 => &["--compressionType=zstd", "--compressionLevel=1"],
            Compression::Zstd3 => &["--compressionType=zstd", "--compressionLevel=3"],
            Compression::None => &[],
        }
    }
    /// The codec of an existing data file, from its name.
    // only the tests call it (a crate-root `pub` item was exempt from dead_code)
    #[allow(dead_code)]
    pub(crate) fn of_file(name: &str) -> Option<Compression> {
        if name.ends_with(".data.json.gz") {
            Some(Compression::Gzip)
        } else if name.ends_with(".data.json.zst") {
            Some(Compression::Zstd3)
        } else if name.ends_with(".data.json") {
            Some(Compression::None)
        } else {
            None
        }
    }
}

/// L4-002: what the manifest keeps per index: each step's child id.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub(crate) struct ChildRef {
    pub(crate) step: String,
    pub(crate) id: String,
    pub(crate) status: String,
}

/// Name suffixes of the non-data files of an index, in either naming (`.index` is Node's
/// `--type=index` file).
pub(crate) const META_SUFFIXES: &[&str] = &[
    "settings",
    "analyzer",
    "mapping",
    "alias",
    "template",
    "index",
    "datastream",
];

/// What a data-file name says: the index, the codec, and the part number of a split dump.
/// searchdump names: `INDEX.data.json[.gz|.zst]`, `INDEX.data.split-N.json[...]`;
/// Node names: `INDEX.json[.gz]`, `INDEX.split-N.json[.gz]`.
pub(crate) fn parse_data_file(name: &str) -> Option<(String, Compression, Option<u64>)> {
    if name == crate::manifest::MANIFEST {
        return None;
    }
    let (stem, c) = if let Some(s) = name.strip_suffix(".json.gz") {
        (s, Compression::Gzip)
    } else if let Some(s) = name.strip_suffix(".json.zst") {
        (s, Compression::Zstd3)
    } else if let Some(s) = name.strip_suffix(".json") {
        (s, Compression::None)
    } else {
        return None;
    };
    if let Some(index) = stem.strip_suffix(".data") {
        return (!index.is_empty()).then(|| (index.to_string(), c, None));
    }
    if let Some((head, n)) = stem.rsplit_once(".split-") {
        if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) {
            let head = head.strip_suffix(".data").unwrap_or(head);
            let part: u64 = n.parse().ok()?;
            return (!head.is_empty()).then(|| (head.to_string(), c, Some(part)));
        }
        return None;
    }
    if stem.is_empty()
        || META_SUFFIXES
            .iter()
            .any(|k| stem.ends_with(&format!(".{k}")))
    {
        return None;
    }
    Some((stem.to_string(), c, None))
}

/// Whether a data-file name is in searchdump naming (`.data.` before the extension).
pub(crate) fn rs_named(name: &str) -> bool {
    name.contains(".data.json") || name.contains(".data.split-")
}

/// N09 (1.5): property tests for the file names a load classifies (PROPTEST_CASES overrides
/// the 2000 cases).
#[cfg(test)]
mod props {
    use super::*;
    use crate::files::{item_file, node_item_file};
    use proptest::prelude::*;

    fn cases() -> u32 {
        std::env::var("PROPTEST_CASES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(2_000)
    }

    fn codec() -> impl Strategy<Value = Compression> {
        prop_oneof![
            Just(Compression::Gzip),
            Just(Compression::Zstd1),
            Just(Compression::Zstd3),
            Just(Compression::None),
        ]
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: cases(), ..ProptestConfig::default() })]

        /// searchdump naming: a data file or split part names its index, codec and part back,
        /// whatever dots or `split-` the index name holds.
        #[test]
        fn searchdump_data_names_round_trip(
            index in "[a-z0-9][a-z0-9._-]{0,30}",
            c in codec(),
            part in proptest::option::of(0u64..100_000),
        ) {
            let name = match part {
                None => item_file(&index, "data", c),
                Some(n) => format!("{index}.data.split-{n}.{}", c.suffix()),
            };
            let (i, got, p) = parse_data_file(&name).expect("a data file");
            prop_assert_eq!(&i, &index);
            prop_assert_eq!(got.suffix(), c.suffix());
            prop_assert_eq!(p, part);
            prop_assert!(rs_named(&name));
        }

        /// Node naming (no dots in the index name: `INDEX.TYPE.json` would be ambiguous there).
        #[test]
        fn node_data_names_round_trip(
            index in "[a-z0-9][a-z0-9_-]{0,30}",
            gz in any::<bool>(),
            part in proptest::option::of(0u64..100_000),
        ) {
            let c = if gz { Compression::Gzip } else { Compression::None };
            let name = match part {
                None => node_item_file(&index, "data", c),
                Some(n) => format!("{index}.split-{n}.{}", c.suffix()),
            };
            prop_assert_eq!(parse_data_file(&name), Some((index, c, part)));
            prop_assert!(!rs_named(&name));
        }

        /// The non-data files of an index, in either naming, are never taken for data.
        #[test]
        fn meta_files_are_never_data(
            index in "[a-z0-9][a-z0-9._-]{0,30}",
            kind in proptest::sample::select(META_SUFFIXES),
            c in codec(),
            node in any::<bool>(),
        ) {
            let name = if node { node_item_file(&index, kind, c) } else { item_file(&index, kind, c) };
            prop_assert_eq!(parse_data_file(&name), None, "{}", name);
        }
    }
}

// N09 (1.5): searchdump-multi's file formats, compiled from the binary's own sources (a binary
// crate cannot be a dependency). `formats.rs` and `manifest.rs` name their neighbours through
// `crate::cli` and `crate::child`; these re-exports point those paths at the real types.
#[allow(dead_code, unreachable_pub)]
#[path = "../../src/bin/searchdump-multi/formats.rs"]
mod formats;
#[allow(dead_code, unreachable_pub)]
#[path = "../../src/bin/searchdump-multi/manifest.rs"]
mod manifest;
#[allow(dead_code, unreachable_pub)]
#[path = "../../src/bin/searchdump-multi/child/stats.rs"]
mod stats;
#[allow(unused_imports)]
mod cli {
    pub(crate) use crate::formats::{Compression, Layout};
}
#[allow(unused_imports)]
mod child {
    pub(crate) use crate::formats::ChildRef;
}

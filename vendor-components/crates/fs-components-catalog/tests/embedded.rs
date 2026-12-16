//! The exported contract files are exactly the files of `contract/` of this repository: none missing, none extra, in order.
//!
//! Pattern: none - a test file.

use std::path::Path;

use fs_components_catalog::{BLOCK_FILES, BlockCatalog, CONTRACT};

fn contract_dir() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../contract"))
}

fn text(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn the_contract_is_the_file() {
    assert_eq!(CONTRACT, text(&contract_dir().join("contract.toml")));
}

#[test]
fn every_block_file_is_listed_in_file_name_order() {
    let blocks = contract_dir().join("blocks");
    let mut on_disk: Vec<String> = std::fs::read_dir(&blocks)
        .expect("contract/blocks")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .filter(|n| Path::new(n).extension().is_some_and(|x| x == "toml"))
        .collect();
    on_disk.sort();
    let listed: Vec<&str> = BLOCK_FILES.iter().map(|(n, _)| *n).collect();
    assert_eq!(listed, on_disk, "BLOCK_FILES of contract/src/lib.rs");
    for (name, embedded) in BLOCK_FILES {
        assert_eq!(*embedded, text(&blocks.join(name)), "{name}");
    }
}

/// What a consumer does with the export.
#[test]
fn the_export_reads_as_a_catalog() {
    BlockCatalog::read(CONTRACT, BLOCK_FILES).expect("the embedded contract reads");
}

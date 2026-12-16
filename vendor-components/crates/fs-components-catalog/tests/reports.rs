//! The key `reports` (contract 0.17): which blocks of the real contract report a choice, and what the reader refuses. That the key
//! matches what the components do is held by `crates/fs-components/tests/reports_choice.rs`.

use fs_components_catalog::{BLOCK_FILES, BlockCatalog, CONTRACT, Report, read_blocks};

#[test]
fn the_real_contract_names_the_blocks_that_report_a_choice() {
    let catalog = BlockCatalog::read(CONTRACT, BLOCK_FILES).expect("the contract reads");
    let reporting: Vec<&str> = catalog
        .iter()
        .filter(|b| b.reports_choice())
        .map(|b| b.name.as_str())
        .collect();
    assert_eq!(
        reporting,
        [
            "grid",
            "lightbox",
            "list",
            "select",
            "table",
            "tile-grid",
            "tree"
        ]
    );
}

#[test]
fn a_block_without_the_key_reports_nothing() {
    let blocks = read_blocks(
        "t.toml",
        "[block.a]\naccepts = []\nreports = []\n[block.b]\naccepts = []\n",
    )
    .expect("reads");
    assert!(
        blocks
            .iter()
            .all(|b| b.reports.is_empty() && !b.reports_choice())
    );
    let one = read_blocks(
        "t.toml",
        "[block.a]\naccepts = []\nreports = [\"choice\"]\n",
    )
    .expect("reads");
    assert_eq!(one[0].reports, [Report::Choice]);
}

#[test]
fn a_wrong_word_a_word_twice_and_a_wrong_shape_are_problems() {
    for bad in [
        "[\"choise\"]",
        "[\"choice\", \"choice\"]",
        "\"choice\"",
        "[1]",
    ] {
        let text = format!("[block.a]\naccepts = []\nreports = {bad}\n");
        let problems = read_blocks("t.toml", &text).expect_err(bad);
        assert_eq!(problems.len(), 1, "{bad}");
        assert_eq!(
            problems[0].code(),
            fs_components_catalog::AcceptsCode::LayoutInvalid,
            "{bad}"
        );
    }
}

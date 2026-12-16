//! The key `mark` (contract 0.18): a source that fills the channel `mark` is bound only to a block that draws it or shows no record.
//! That `drawn` matches what the components do is held by `crates/fs-components/tests/draws_mark.rs`.
//!
//! Mutants (each must turn a test red): `check_mark` always answers Ok, or a block without the key counts as drawing it ->
//! `a_source_with_a_mark_is_refused_by_a_block_that_does_not_say_it`.

use fs_components_catalog::{
    AcceptsCode, BLOCK_FILES, BlockCatalog, CONTRACT, MarkRule, read_blocks,
};

fn real() -> BlockCatalog {
    BlockCatalog::read(CONTRACT, BLOCK_FILES).expect("the contract reads")
}

#[test]
fn a_source_with_a_mark_is_refused_by_a_block_that_does_not_say_it() {
    let catalog = real();
    for name in ["search-hit", "tablist", "field-card", "program-row"] {
        let block = catalog.block(name).expect(name);
        let refused = block.check_mark(&["label", "mark"]).expect_err(name);
        assert_eq!(refused.code(), AcceptsCode::MarkNotDrawn, "{name}");
        assert!(block.check_mark(&["label"]).is_ok(), "{name}");
    }
    for name in [
        "contact-row",
        "grid",
        "table",
        "tree",
        "tile-grid",
        "select",
        "detail-page",
        "toolbar",
    ] {
        let block = catalog.block(name).expect(name);
        assert!(block.check_mark(&["label", "mark"]).is_ok(), "{name}");
    }
}

#[test]
fn a_wrong_word_is_a_problem() {
    for bad in ["\"drawm\"", "true", "[\"drawn\"]"] {
        let text = format!("[block.a]\naccepts = []\nmark = {bad}\n");
        let problems = read_blocks("t.toml", &text).expect_err(bad);
        assert_eq!(problems[0].code(), AcceptsCode::LayoutInvalid, "{bad}");
    }
    let none = read_blocks("t.toml", "[block.a]\naccepts = []\n").expect("reads");
    assert_eq!(none[0].mark, MarkRule::Refused);
}

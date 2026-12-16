//! The block `list` (contract 0.19): the base of the list kinds, read from the real contract files. It has the form `rows`, the
//! command slots `activate` and `menu`, reports the choice, and takes no channel `mark` until the binding draws it.

use fs_components_catalog::{BLOCK_FILES, BlockCatalog, CONTRACT, SlotKind};

fn real() -> BlockCatalog {
    BlockCatalog::read(CONTRACT, BLOCK_FILES).expect("the contract reads")
}

#[test]
fn the_list_is_a_block_with_its_form_and_its_commands() {
    let catalog = real();
    let list = catalog.block("list").expect("the block list");
    assert_eq!(list.widget.as_deref(), Some("List"));
    assert_eq!(
        list.forms
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["rows@^1.0.0"]
    );
    let commands: Vec<&str> = list
        .accepts
        .iter()
        .filter(|slot| slot.kind == SlotKind::Command)
        .map(|slot| slot.name.as_str())
        .collect();
    assert_eq!(commands, ["activate", "menu"]);
    assert!(list.reports_choice());
}

#[test]
fn the_kinds_keep_their_names_and_no_second_block_is_made_for_them() {
    let catalog = real();
    for kind in ["table", "tree", "grid", "tile-grid"] {
        assert!(catalog.block(kind).is_some(), "{kind} stays");
    }
    assert!(
        catalog.block("tiles").is_none(),
        "tile-grid IS the tiles kind (Q5)"
    );
}

#[test]
fn the_block_says_which_capabilities_it_has_and_a_block_without_the_key_has_none() {
    use fs_types::CheckedName;
    let catalog = real();
    let has: Vec<&str> = catalog
        .block("list")
        .expect("list")
        .has
        .iter()
        .map(CheckedName::as_str)
        .collect();
    assert_eq!(has, ["shows-many", "pages"]);
    assert_eq!(catalog.block("table").expect("table").has.len(), 0);
}

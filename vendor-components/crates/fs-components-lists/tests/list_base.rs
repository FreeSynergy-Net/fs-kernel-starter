//! The base of the list kinds (H-1, W1): the model keeps the known keys in order and tells them as a `Listing`; the component
//! entry reads its name and command slots from the real block `list`.

use fs_components_catalog::{BLOCK_FILES, BlockCatalog, CONTRACT};
use fs_components_commands::TextKey;
use fs_components_form::capability::Listed;
use fs_components_form::component::{Component, Content, Family, ItemKey, ShownValue};
use std::sync::Arc;

use fs_components_form::capability::PageSource;
use fs_components_lists::list::{
    ListComponent, ListItem, ListModel, ListProblem, ListShaped, PartSpec, RowPages,
};
use fs_components_lists::list_view::{Row, VecRows};
use fs_types::Choice;
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::{PartName, ValueKindName};

fn key(word: &str) -> ItemKey {
    ItemKey::Choice(Choice::pick(word, &[word.to_owned()]).expect("a word"))
}

fn item(word: &str) -> ListItem {
    let kind = ValueKindName::parse("text").expect("a kind name");
    ListItem::new(
        key(word),
        ShownValue {
            kind,
            content: Content::Missing,
        },
    )
}

fn model() -> ListModel {
    let part = PartSpec::new(
        PartName::parse("title").expect("a part"),
        ValueKindName::parse("text").expect("a kind name"),
        TextKey::new("list.title"),
    );
    ListModel::new(vec![part], vec![item("b"), item("a"), item("c")]).expect("distinct keys")
}

#[test]
fn the_model_knows_the_keys_in_order_and_tells_them_as_a_listing() {
    let model = model();
    assert_eq!(model.keys(), [key("b"), key("a"), key("c")]);
    assert_eq!(model.listing().items(), model.keys().as_slice());
    assert_eq!(model.list().items().len(), 3);
    assert!(model.item(&key("a")).is_some());
    assert!(
        model.item(&key("z")).is_none(),
        "an unknown key is nothing, never a jump"
    );
}

#[test]
fn the_parts_are_names_and_a_text_key_never_words() {
    let model = model();
    let part = &model.parts()[0];
    assert_eq!(part.part().as_str(), "title");
    assert_eq!(part.kind().as_str(), "text");
    assert_eq!(part.label().as_str(), "list.title");
}

#[test]
fn the_component_is_made_from_the_block_of_the_contract() {
    let catalog = BlockCatalog::read(CONTRACT, BLOCK_FILES).expect("the contract reads");
    let block = catalog.block("list").expect("the block list");
    let component = ListComponent::of(block).expect("the entry");
    assert_eq!(component.name().as_str(), "list");
    assert_eq!(component.families(), [Family::Flat]);
    assert!(
        component.serves().is_empty(),
        "a set serves no single value"
    );
    let commands: Vec<&str> = component
        .commands()
        .iter()
        .map(CheckedName::as_str)
        .collect();
    assert_eq!(commands, ["activate", "menu"]);
    let roles: Vec<&str> = component
        .part_roles()
        .iter()
        .map(CheckedName::as_str)
        .collect();
    assert_eq!(roles, ["cell"]);
}

#[test]
fn k1_a_model_refuses_two_items_with_one_key() {
    let part = PartSpec::new(
        PartName::parse("title").expect("a part"),
        ValueKindName::parse("text").expect("a kind name"),
        TextKey::new("list.title"),
    );
    let refused = ListModel::new(vec![part], vec![item("a"), item("b"), item("a")]);
    assert_eq!(refused.err(), Some(ListProblem::DuplicateKey(key("a"))));
}

#[test]
fn row_pages_carry_the_keys_of_an_old_row_source_page_by_page() {
    let rows: Vec<Row> = (0..5)
        .map(|n| Row::new(format!("https://example.org/r{n}"), Vec::new()))
        .collect();
    let pages = RowPages::new(Arc::new(VecRows::new(rows)), 2);
    let first = pages.page(None);
    let second = pages.page(first.next.as_ref());
    let third = pages.page(second.next.as_ref());
    assert_eq!(
        [first.items.len(), second.items.len(), third.items.len()],
        [2, 2, 1]
    );
    assert!(third.next.is_none(), "the last page has no next");
}

#[test]
fn k_list_4_no_string_or_bare_flag_in_a_public_signature_of_the_list_module() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/list");
    let mut found = Vec::new();
    for file in std::fs::read_dir(&dir).expect("the list module") {
        let path = file.expect("a file").path();
        let text = std::fs::read_to_string(&path).expect("readable");
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            if !line.trim_start().starts_with("pub fn ") {
                continue;
            }
            let mut signature = line.to_owned();
            while !signature.contains('{') && !signature.trim_end().ends_with(';') {
                signature.push_str(lines.next().unwrap_or("{"));
            }
            if ["String", "&str", "bool"]
                .iter()
                .any(|bare| signature.contains(bare))
            {
                found.push(signature);
            }
        }
    }
    assert!(found.is_empty(), "bare primitives: {found:?}");
}

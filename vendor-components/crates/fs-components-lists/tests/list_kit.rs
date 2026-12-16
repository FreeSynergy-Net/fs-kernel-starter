//! The kit rows of the list (H-1 W2): `check_capabilities` on both mount paths (K-list-1, R3), the declared `has` against the
//! handle and `check_renew` (K-list-2) with `check_states`.
//!
//! Pattern: Object Mother (see `common`).

mod common;

use std::sync::Arc;

use fs_components_core::flat::Widget;
use fs_components_form::capability::Listing;
use fs_components_form::capability::{Capabilities, Told};
use fs_components_form::component::{check_capabilities, check_renew, check_states};
use fs_components_form::state::StateName;
use fs_components_lists::list::{List, ListComponent, ListModel, MountedList};
use fs_types::contract_name::CheckedName;

use common::*;

fn the_two(handle: &dyn MountedList<ListModel>) -> Capabilities<'_> {
    Capabilities {
        shows_many: Some(handle),
        pages: Some(handle),
        ..Capabilities::NONE
    }
}

#[test]
fn k_list_1_both_mount_paths_report_exactly_shows_many_and_pages() {
    let asked = Arc::default();
    let entry = list(&asked, pair(0));
    let by_model = entry.mount_model(model(&["a", "b", "c"]), ctx());
    let by_list = entry.mount_list(model(&["a", "b", "c"]), ctx());
    assert_eq!(check_capabilities(&*by_list, &the_two(&*by_list)), []);
    assert_eq!(check_capabilities(&*by_model, &the_two(&*by_list)), []);
    assert_eq!(
        by_model.capabilities().names(),
        by_list.capabilities().names()
    );
}

#[test]
fn k_list_1_the_declared_has_equals_the_implemented_both_ways() {
    let asked = Arc::default();
    let entry = list(&asked, pair(0));
    let handle = entry.mount_list(model(&["a"]), ctx());
    let reported: Vec<String> = handle
        .capabilities()
        .names()
        .iter()
        .map(|n| n.as_str().to_owned())
        .collect();
    let declared = |e: &ListComponent| -> Vec<String> {
        e.declares().iter().map(|k| k.as_str().to_owned()).collect()
    };
    assert_eq!(
        declared(&entry),
        reported,
        "the block says what the handle is"
    );
    // a block that declares one capability too many, or too few, is not equal
    let mut more = block();
    more.has
        .push(fs_types::KindKey::parse("links").expect("word"));
    let mut fewer = block();
    fewer.has.pop();
    for block in [more, fewer] {
        let other = ListComponent::of(&block).expect("the entry");
        assert_ne!(declared(&other), reported);
    }
}

#[test]
fn k_list_2_renew_keeps_current_and_selection_and_the_states_hold() {
    let asked = Arc::default();
    let handle = list(&asked, pair(0)).mount_list(model(&["a", "b", "c"]), ctx());
    let keys = |words: &[&str]| Listing::new(words.iter().map(|w| key(w)).collect());
    assert_eq!(
        check_renew(&*handle, &keys(&["a", "b", "c"]), &keys(&["b", "c", "d"])),
        []
    );
    let words = "default hover focus cursor pressed selected current checked expanded collapsed disabled unsupported \
                 busy invalid required readonly open editing locked hidden invisible withheld";
    let listed: Vec<StateName> = words
        .split_whitespace()
        .map(|w| StateName::parse(w).expect("word"))
        .collect();
    assert_eq!(check_states(&*handle, &listed), []);
}

#[test]
fn a_refreshed_model_tells_its_keys_to_the_selection() {
    let handle = list(&Arc::default(), pair(0)).mount_list(model(&["a", "b"]), ctx());
    assert_eq!(handle.many().items(), [key("a"), key("b")]);
    let _ = handle.select(&key("b"));
    let told = handle.refresh_model(model(&["b", "c"]));
    assert!(matches!(told, Told::Yes(_)));
    assert_eq!(handle.many().items(), [key("b"), key("c")]);
    assert_eq!(handle.many().selected().0, [key("b")]);
}

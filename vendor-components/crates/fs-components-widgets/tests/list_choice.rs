//! `grid`, `table`, `tree` and `tile-grid` over records, through their `FormView` and the real window input: a row reports the choice to the page
//! scope, sends `activate` and `menu`, is marked, and a removed record is no choice any more.
//!
//! Tests: the router and hit test of a window (`common::Input`), a `MemoryScope` as the page and a recording write port. Pictures
//! are kept when `FS_COMP_SHOTS` names a directory (`list-choice-<block>.png`).
//!
//! Mutants (each must turn a test red):
//! - `ChoosingRows::choose` does not tell the scope                 -> `a_click_chooses_the_record_and_sends_activate`
//! - `RowCommands::send` chooses only after `allowed`               -> `a_refused_command_still_chooses_the_row`
//! - a cell, row or item binds no right click                       -> `a_right_click_chooses_and_asks_the_menu_of_that_record`
//! - `drop_removed` is not called on `refresh`                      -> `a_removed_record_is_no_choice_any_more`
//! - `drop_removed` ignores `before` (drops any unknown choice)     -> `a_choice_of_another_list_is_left_alone`
//! - Space in the tree sends `activate`                             -> `the_keys_of_the_host_reach_grid_and_tree`
//! - the tiles get `FireRow` instead of `ChoosingRows`              -> `a_click_chooses_the_record_and_sends_activate`
//! - the chosen tile is not marked                                  -> `the_chosen_row_is_marked_and_pictured`
//! - `TileGrid::press` leaves Enter to the grid                     -> `the_keys_of_the_host_reach_the_tiles`
//! - the tiles do not call `drop_removed` on `refresh`              -> `a_removed_record_is_no_choice_any_more`

mod common;
mod record_rig;

use common::{Input, draw, layout, serial};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::keys::Key;
use fs_components_core::page_scope::PageScope;
use fs_components_core::states::Load;
use fs_components_lists::{grid, table, tree_view};
use fs_components_widgets::tile_grid;
use record_rig::{Rig, rig_over};

fn input(keys: &[&str]) -> FormInput {
    FormInput {
        form: "rows@1.0.0".to_owned(),
        rows: keys
            .iter()
            .map(|k| FormRow::of(k, &[("label", &format!("Person {k}"))]))
            .collect(),
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

fn rig(view: &dyn BlincFormView, refuse: bool) -> Rig {
    rig_over(view, refuse, input(&["a", "b"]))
}

/// The four lists with the id of the thing a person clicks for the record `b`.
fn lists() -> [(&'static str, &'static dyn BlincFormView, &'static str); 4] {
    [
        ("grid", &grid::form_view::View, "rows-cell-b-label"),
        ("table", &table::form_view::View, "rows-row-1"),
        ("tree", &tree_view::form_view::View, "rows-row-b"),
        ("tiles", &tile_grid::form_view::View, "tiles-tile-b"),
    ]
}

#[test]
fn a_click_chooses_the_record_and_sends_activate() {
    let _g = serial();
    for (name, view, at) in lists() {
        let rig = rig(view, false);
        let mut tree = layout(rig.mounted.build(600.0, 400.0), 600.0, 400.0);
        Input::new().click(&mut tree, at);
        assert_eq!(rig.chosen().as_deref(), Some("b"), "{name}");
        assert_eq!(rig.logged(), ["activate b"], "{name}");
    }
}

#[test]
fn a_right_click_chooses_and_asks_the_menu_of_that_record() {
    let _g = serial();
    for (name, view, at) in lists() {
        let rig = rig(view, false);
        let mut tree = layout(rig.mounted.build(600.0, 400.0), 600.0, 400.0);
        Input::new().right_click(&mut tree, at);
        assert_eq!(rig.chosen().as_deref(), Some("b"), "{name}");
        assert_eq!(rig.logged(), ["menu b"], "{name}");
    }
}

#[test]
fn a_refused_command_still_chooses_the_row() {
    let _g = serial();
    for (name, view, at) in lists() {
        let rig = rig(view, true);
        let mut tree = layout(rig.mounted.build(600.0, 400.0), 600.0, 400.0);
        Input::new().click(&mut tree, at);
        assert_eq!(rig.chosen().as_deref(), Some("b"), "{name}");
        assert!(rig.logged().is_empty(), "{name}");
    }
}

#[test]
fn the_keys_of_the_host_reach_grid_and_tree() {
    let _g = serial();
    for view in [lists()[0].1, lists()[2].1] {
        let rig = rig(view, false);
        assert!(rig.mounted.key(Key::Down));
        assert_eq!(rig.chosen(), None, "walking chooses nothing");
        assert!(rig.mounted.key(Key::Enter));
        assert_eq!(rig.chosen().as_deref(), Some("b"));
        assert!(rig.mounted.key(Key::Other(93)), "the Menu key");
        assert_eq!(rig.logged(), ["activate b", "menu b"]);
    }
    let tree = rig(lists()[2].1, false);
    assert!(tree.mounted.key(Key::Space));
    assert_eq!(tree.chosen().as_deref(), Some("a"));
    assert!(tree.logged().is_empty(), "Space in a tree only chooses");
}

#[test]
fn the_keys_of_the_host_reach_the_tiles() {
    let _g = serial();
    let rig = rig(lists()[3].1, false);
    let _drawn = layout(rig.mounted.build(600.0, 400.0), 600.0, 400.0);
    assert!(rig.mounted.key(Key::Right), "two tiles in a row");
    assert_eq!(rig.chosen(), None, "walking chooses nothing");
    assert!(rig.mounted.key(Key::Enter));
    assert_eq!(rig.chosen().as_deref(), Some("b"));
    assert!(rig.mounted.key(Key::Other(93)), "the Menu key");
    assert_eq!(rig.logged(), ["activate b", "menu b"]);
}

#[test]
fn a_removed_record_is_no_choice_any_more() {
    let _g = serial();
    for (name, view, _) in lists() {
        let rig = rig(view, false);
        rig.scope.choose("people", Some("b"));
        rig.mounted.refresh(input(&["a", "b"]));
        assert_eq!(rig.chosen().as_deref(), Some("b"), "{name}: still there");
        let mut loading = input(&[]);
        loading.load = Load::Loading;
        rig.mounted.refresh(loading);
        assert_eq!(rig.chosen().as_deref(), Some("b"), "{name}: being read");
        rig.mounted.refresh(input(&["a", "b"]));
        rig.mounted.refresh(input(&["a"]));
        assert_eq!(rig.chosen(), None, "{name}");
    }
}

#[test]
fn a_choice_of_another_list_is_left_alone() {
    let _g = serial();
    for (name, view, _) in lists() {
        let rig = rig(view, false);
        rig.scope.choose("people", Some("elsewhere"));
        rig.mounted.refresh(input(&["a"]));
        assert_eq!(rig.chosen().as_deref(), Some("elsewhere"), "{name}");
    }
}

#[test]
fn the_chosen_row_is_marked_and_pictured() {
    let _g = serial();
    for (name, view, _) in lists() {
        let rig = rig(view, false);
        let (row, mark) = match name {
            "grid" => ("rows-row-b", "true"),
            "table" => ("rows-row-1", "true"),
            "tiles" => ("tiles-tile-b", "true"),
            _ => ("rows-item-b", "true"),
        };
        let plain = layout(rig.mounted.build(600.0, 160.0), 600.0, 160.0);
        assert_ne!(
            common::attr(&plain, row, "aria-selected").as_deref(),
            Some(mark),
            "{name}"
        );
        rig.scope.choose("people", Some("b"));
        let marked = layout(rig.mounted.build(600.0, 160.0), 600.0, 160.0);
        assert_eq!(
            common::attr(&marked, row, "aria-selected").as_deref(),
            Some(mark),
            "{name}"
        );
        draw(
            rig.mounted.build(600.0, 160.0),
            600,
            160,
            &format!("list-choice-{name}.png"),
        );
    }
}

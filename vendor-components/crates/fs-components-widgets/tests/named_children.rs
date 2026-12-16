//! The tabs look over a set of named children: the edge table, the look of a word, what the person's keys do, and that no child is
//! drawn while nothing is chosen.
//!
//! Tests: unit tests of the public API over a set kept in memory; no window.

mod common;

use std::sync::{Arc, Mutex};

use blinc_layout::div::div;
use common::{attr, layout_with, serial};
use fs_components_widgets::keys::Key;
use fs_components_widgets::named_children::{Edge, Named, NamedChildren, looks, resolve};
use fs_components_widgets::roving::Axis;
use fs_components_widgets::tabs::STYLES;

#[derive(Debug, Default)]
struct Set {
    names: Mutex<Vec<Named>>,
    chosen: Mutex<Option<String>>,
}

impl NamedChildren for Set {
    fn names(&self) -> Vec<Named> {
        self.names.lock().unwrap().clone()
    }

    fn chosen(&self) -> Option<String> {
        self.chosen.lock().unwrap().clone()
    }

    fn choose(&self, key: Option<&str>) {
        *self.chosen.lock().unwrap() = key.map(str::to_owned);
    }
}

#[test]
fn every_edge_is_a_row_of_the_table_and_top_is_the_default() {
    let rows: Vec<(&str, Axis, bool)> = ["top", "bottom", "left", "right"]
        .iter()
        .map(|w| {
            let e = Edge::named(w).unwrap();
            (e.word(), e.axis(), e.names_first())
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("top", Axis::Horizontal, true),
            ("bottom", Axis::Horizontal, false),
            ("left", Axis::Vertical, true),
            ("right", Axis::Vertical, false),
        ]
    );
    assert_eq!(Edge::default().word(), "top");
    assert_eq!(Edge::named("middle"), None);
}

#[test]
fn an_unknown_look_word_is_drawn_as_tabs_and_is_said() {
    let all = looks();
    assert_eq!(all.keys().collect::<Vec<_>>(), ["tabs"]);
    for word in [None, Some(""), Some("tabs")] {
        let found = resolve(&all, word);
        assert_eq!((found.look.key(), found.unknown), ("tabs", None));
    }
    let typo = resolve(&all, Some("tabz"));
    assert_eq!(typo.look.key(), "tabs");
    assert_eq!(typo.unknown.as_deref(), Some("tabz"));
}

#[test]
fn the_child_of_the_chosen_name_is_drawn_and_none_while_nothing_is_chosen() {
    let _g = serial();
    let set = Arc::new(Set::default());
    *set.names.lock().unwrap() = vec![
        Named::new("a", "Home"),
        Named::new("b", "Work").disabled(),
        Named::new("c", "Club"),
    ];
    let drawn: Mutex<Vec<(String, f32, f32)>> = Mutex::default();
    let panel = |key: &str, w: f32, h: f32| {
        drawn.lock().unwrap().push((key.to_owned(), w, h));
        div()
    };
    let all = looks();
    let left = Edge::named("left").unwrap();
    let mounted = resolve(&all, None).look.mount(set.clone(), left);

    let _ = mounted.build(600.0, 400.0, &panel);
    assert!(drawn.lock().unwrap().is_empty(), "nothing chosen: no child");

    set.choose(Some("a"));
    let _ = mounted.build(600.0, 400.0, &panel);
    assert_eq!(drawn.lock().unwrap()[..], [("a".to_owned(), 420.0, 400.0)]);

    // Down skips the disabled name and the choice goes back to the set
    assert!(mounted.key(Key::Down));
    assert_eq!(set.chosen().as_deref(), Some("c"));

    // a choice that is no name draws no child
    set.choose(Some("gone"));
    drawn.lock().unwrap().clear();
    let _ = mounted.build(600.0, 400.0, &panel);
    assert!(drawn.lock().unwrap().is_empty());
}

// Mutant: `build` ignores `names_first` (bottom and right drawn like top and left).
#[test]
fn the_names_stand_on_the_edge_the_setting_says() {
    let _g = serial();
    // edge, where the row of names starts, where the child starts (600 x 400, names 48 high or 180 wide)
    for (word, names_at, child_at) in [
        ("top", (0.0, 0.0), (0.0, 48.0)),
        ("bottom", (0.0, 352.0), (0.0, 0.0)),
        ("left", (0.0, 0.0), (180.0, 0.0)),
        ("right", (420.0, 0.0), (0.0, 0.0)),
    ] {
        let set = Arc::new(Set::default());
        *set.names.lock().unwrap() = vec![Named::new("a", "Home")];
        set.choose(Some("a"));
        let mounted = resolve(&looks(), None)
            .look
            .mount(set, Edge::named(word).unwrap());
        let ui = mounted.build(600.0, 400.0, &|_, w, h| div().w(w).h(h));
        let tree = layout_with(ui, 600.0, 400.0, STYLES);
        let at = |id: &str| {
            let node = tree.query_by_id(id).expect(id);
            let b = tree.get_absolute_bounds(node).unwrap();
            (b.x, b.y)
        };
        // the row stands inside the padding of its box: well under 20 px
        let (x, y) = at("frame-tabs");
        assert!(
            (0.0..20.0).contains(&(x - names_at.0)) && (0.0..20.0).contains(&(y - names_at.1)),
            "{word}: names at {x},{y}"
        );
        assert_eq!(at("frame-tabs-panel-a"), child_at, "{word}: child");
    }
}

// Mutant: `Tabs::follow(None)` leaves the row as it is (no `unchoose`): the first name stays marked.
#[test]
fn no_name_is_marked_while_nothing_is_chosen() {
    let _g = serial();
    let set = Arc::new(Set::default());
    *set.names.lock().unwrap() = vec![Named::new("a", "Home"), Named::new("c", "Club")];
    let mounted = resolve(&looks(), None)
        .look
        .mount(set.clone(), Edge::default());
    let marked = || {
        let ui = mounted.build(600.0, 400.0, &|_, _, _| div());
        let tree = layout_with(ui, 600.0, 400.0, STYLES);
        ["a", "c"]
            .map(|key| attr(&tree, &format!("frame-tabs-tab-{key}"), "aria-selected").expect(key))
    };
    assert_eq!(marked(), ["false", "false"], "nothing chosen yet");
    set.choose(Some("c"));
    assert_eq!(marked(), ["false", "true"]);
    set.choose(None);
    assert_eq!(marked(), ["false", "false"], "the choice was taken back");
}

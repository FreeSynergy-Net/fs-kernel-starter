//! The controls of Blinc inside the select: the list of several choices (opens, stays open, tells every tick, its offer to
//! create) and the inline suggestion of the typed name.
//!
//! Tests: the window's own router and key order, `frame` after each input; nothing is drawn.

mod common;

use std::sync::{Arc, Mutex};

use blinc_layout::prelude::RenderTree;
use common::{Input, attr, frame, layout_with, serial};
use fs_components_widgets::select::{Entry, Labels, Props, STYLES, Select};

type Log = Arc<Mutex<Vec<String>>>;

fn three() -> Vec<Entry> {
    vec![
        Entry::new("urn:b:1", "Home"),
        Entry::new("urn:b:2", "Work"),
        Entry::new("urn:b:3", "Club"),
    ]
}

fn logged(props: Props, log: &Log, asked: &Log) -> Select {
    let (l, a) = (Arc::clone(log), Arc::clone(asked));
    Select::new("boards", &Labels::default(), three(), props)
        .id("s")
        .on_change(move |now| l.lock().unwrap().push(now.join(",")))
        .on_create(move || a.lock().unwrap().push("create".to_owned()))
}

fn show(s: &Select) -> RenderTree {
    layout_with(s.build(), 500.0, 400.0, STYLES)
}

fn settle(tree: &mut RenderTree) {
    frame(tree, 500.0, 400.0);
    frame(tree, 500.0, 400.0);
}

fn open(tree: &mut RenderTree, input: &mut Input) {
    let node = tree.query_by_id("s-control").expect("control");
    let b = tree.get_absolute_bounds(node).expect("bounds");
    input.click_at(tree, b.x + 240.0, b.y + 16.0);
    settle(tree);
}

fn checked(tree: &RenderTree, iri: &str) -> Option<String> {
    attr(tree, &format!("s-option-{iri}"), "aria-checked")
}

#[test]
fn several_choices_are_a_list_that_stays_open_and_tells_every_tick() {
    let _g = serial();
    let (log, asked) = (Log::default(), Log::default());
    let s = logged(Props::default().multiple(true), &log, &asked);
    let mut tree = show(&s);
    let mut input = Input::new();
    assert_eq!(checked(&tree, "urn:b:3"), None, "closed: no rows");
    open(&mut tree, &mut input);
    assert_eq!(checked(&tree, "urn:b:3").as_deref(), Some("false"));
    for iri in ["urn:b:3", "urn:b:1", "urn:b:2"] {
        input.click(&mut tree, &format!("s-option-{iri}"));
        settle(&mut tree);
        assert_eq!(checked(&tree, iri).as_deref(), Some("true"), "{iri}");
    }
    input.click(&mut tree, "s-option-urn:b:3");
    settle(&mut tree);
    assert_eq!(checked(&tree, "urn:b:3").as_deref(), Some("false"));
    assert_eq!(
        *log.lock().unwrap(),
        vec![
            "urn:b:3",
            "urn:b:1,urn:b:3",
            "urn:b:1,urn:b:2,urn:b:3",
            "urn:b:1,urn:b:2"
        ]
    );
    assert!(
        asked.lock().unwrap().is_empty(),
        "a press on a row of the open list is not a press on the offer under it"
    );
}

#[test]
fn the_offer_to_create_stays_under_the_list_of_several_choices() {
    let _g = serial();
    let (log, asked) = (Log::default(), Log::default());
    let s = logged(Props::default().multiple(true), &log, &asked);
    let mut tree = show(&s);
    Input::new().click(&mut tree, "s-create");
    assert_eq!(*asked.lock().unwrap(), vec!["create"]);
}

#[test]
fn filter_with_several_choices_is_supported() {
    let _g = serial();
    let props = Props::default().multiple(true).filter(true);
    let s = Select::new("boards", &Labels::default(), three(), props).id("s");
    assert!(!s.unsupported());
    assert_eq!(attr(&show(&s), "s", "data-state"), None);
}

#[test]
fn the_typed_name_takes_the_suggestion_with_the_right_arrow() {
    let _g = serial();
    let (log, asked) = (Log::default(), Log::default());
    let s = logged(Props::default().suggest(true), &log, &asked);
    let mut tree = show(&s);
    let mut input = Input::new();
    input.click(&mut tree, "s-field");
    for ch in ['W', 'o'] {
        tree.broadcast_text_input_event(ch, false, false, false, false);
        settle(&mut tree);
    }
    assert!(s.chosen().is_empty(), "a suggestion is not a choice");
    input.key(&mut tree, 39);
    settle(&mut tree);
    assert_eq!(s.chosen(), vec!["urn:b:2"]);
    assert_eq!(*log.lock().unwrap(), vec!["urn:b:2"]);
}

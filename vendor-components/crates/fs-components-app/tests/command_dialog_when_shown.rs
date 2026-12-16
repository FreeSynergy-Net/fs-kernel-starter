//! A day or a time chosen in a picker is SHOWN in the field at once, not only sent on save.
//!
//! Mutant (each test of a day or of a date with time is red): the chosen parts are written but the field is not drawn again.
#![allow(clippy::pedantic)]

#[path = "ask_common/mod.rs"]
mod ask_common;

use ask_common::{Rig, rig};
use blinc_layout::renderer::ElementType;
use fs_components_form::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_form::form_write::WriteValue;
use fs_components_styles::StyleId;

fn open(kind: AskKind, value: &str) -> Rig {
    let mut start = AskField::new("start", kind, "Start");
    start.default = vec![WriteValue::Time(value.to_owned())];
    let ask = CommandAsk {
        title: "New event".to_owned(),
        items: vec![AskItem::Field(start)],
        confirm: None,
    };
    let mut r = rig(ask, StyleId::Admin, false, (900.0, 640.0));
    r.h.settle();
    r
}

/// The words drawn inside the element `id`.
fn shown(r: &Rig, id: &str) -> Vec<String> {
    let mut left = vec![
        r.h.tree
            .query_by_id(id)
            .unwrap_or_else(|| panic!("no {id}")),
    ];
    let mut words = Vec::new();
    while let Some(node) = left.pop() {
        match r.h.tree.get_render_node(node).map(|n| &n.element_type) {
            Some(ElementType::Text(t)) => words.push(t.content.clone()),
            Some(ElementType::StyledText(t)) => words.push(t.content.clone()),
            _ => {}
        }
        left.extend(r.h.tree.layout().children(node));
    }
    words.retain(|w| !w.is_empty());
    words
}

fn click_and_settle(r: &mut Rig, id: &str) {
    r.h.click(id);
    r.h.settle();
}

#[test]
fn a_chosen_day_stands_in_the_field() {
    let mut r = open(AskKind::Date, "2026-12-15");
    assert_eq!(shown(&r, "ask-f-start-0-day"), ["15"]);
    click_and_settle(&mut r, "ask-f-start-0-when-day-trigger");
    click_and_settle(&mut r, "cal-cell-22");
    assert_eq!(shown(&r, "ask-f-start-0-day"), ["22"]);
}

#[test]
fn a_chosen_day_and_a_chosen_time_stand_in_a_date_with_time() {
    let mut r = open(AskKind::DateTime, "2026-12-15T10:00:00+01:00");
    click_and_settle(&mut r, "ask-f-start-0-when-day-trigger");
    click_and_settle(&mut r, "cal-cell-22");
    assert_eq!(shown(&r, "ask-f-start-0-date"), ["2026-12-22"]);
    click_and_settle(&mut r, "ask-f-start-0-when-time-trigger");
    click_and_settle(&mut r, "ask-f-start-0-when-time-opt-0030");
    let time = shown(&r, "ask-f-start-0-time");
    assert!(time.iter().any(|w| w.starts_with("00:30")), "{time:?}");
}

#[test]
fn a_chosen_time_of_day_stands_in_the_field() {
    let mut r = open(AskKind::Time, "09:00");
    click_and_settle(&mut r, "ask-f-start-0-trigger");
    click_and_settle(&mut r, "ask-f-start-0-opt-0045");
    let words: Vec<String> =
        r.h.tree
            .iter_nodes()
            .filter_map(|(_, n)| match &n.element_type {
                ElementType::Text(t) => Some(t.content.clone()),
                _ => None,
            })
            .collect();
    assert!(words.iter().any(|w| w == "00:45"), "{words:?}");
    assert!(!words.iter().any(|w| w == "09:00"), "{words:?}");
}

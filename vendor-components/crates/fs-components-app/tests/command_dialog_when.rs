//! The block `when-input` in the command dialog: a day chosen in the small month and a time chosen in the list are written into the
//! field and sent; the offset stays; a time of day that is none is said. Pictures: `FS_COMP_SHOTS=<dir>` keeps them.
//!
//! Mutants (each makes a test here red): the chosen day is not written into the field (`a_day_chosen_in_the_month_is_sent`); the
//! offset is dropped when a time is chosen (`a_time_chosen_in_the_list_keeps_the_offset`).
#![allow(clippy::pedantic)]

#[path = "ask_common/mod.rs"]
mod ask_common;

use std::path::PathBuf;

use ask_common::menu_common::composed;
use ask_common::{Rig, rig};
use fs_components_form::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_form::form_write::WriteValue;
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;

const SIZE: (f32, f32) = (900.0, 640.0);

fn open(kind: AskKind, value: &str) -> Rig {
    let mut start = AskField::new("start", kind, "Start");
    start.default = vec![WriteValue::Time(value.to_owned())];
    let ask = CommandAsk {
        title: "New event".to_owned(),
        items: vec![AskItem::Field(start)],
        confirm: None,
    };
    let mut r = rig(ask, StyleId::Admin, false, SIZE);
    r.h.settle();
    r
}

fn sent(r: &mut Rig) -> Vec<WriteValue> {
    r.h.click("ask-ok");
    let done = r.submitted();
    assert_eq!(done.len(), 1, "one submit");
    done[0].iter().map(|a| a.value.clone()).collect()
}

fn time(text: &str) -> Vec<WriteValue> {
    vec![WriteValue::Time(text.to_owned())]
}

/// December 2026 starts on a Tuesday: with the week on Monday the cell 22 is the 22nd.
fn choose_the_22nd(r: &mut Rig) {
    r.h.click("ask-f-start-0-when-day-trigger");
    r.h.settle();
    r.h.click("cal-cell-22");
    r.h.settle();
}

#[test]
fn a_day_chosen_in_the_month_is_sent() {
    let mut r = open(AskKind::Date, "2026-12-15");
    choose_the_22nd(&mut r);
    assert_eq!(sent(&mut r), time("2026-12-22"));
}

#[test]
fn a_day_chosen_for_a_date_with_time_keeps_the_time() {
    let mut r = open(AskKind::DateTime, "2026-12-15T10:00:00+01:00");
    choose_the_22nd(&mut r);
    assert_eq!(sent(&mut r), time("2026-12-22T10:00:00+01:00"));
}

#[test]
fn a_time_chosen_in_the_list_keeps_the_offset() {
    let mut r = open(AskKind::DateTime, "2026-12-15T10:00:00+01:00");
    r.h.click("ask-f-start-0-when-time-trigger");
    r.h.settle();
    r.h.click("ask-f-start-0-when-time-opt-0030");
    r.h.settle();
    assert_eq!(sent(&mut r), time("2026-12-15T00:30:00+01:00"));
}

#[test]
fn a_time_of_day_is_typed_or_chosen_and_nonsense_is_said() {
    let mut r = open(AskKind::Time, "09:00");
    r.h.click("ask-f-start-0-trigger");
    r.h.settle();
    r.h.click("ask-f-start-0-opt-0045");
    r.h.settle();
    assert_eq!(sent(&mut r), time("00:45"));

    // one window at a time (the harness holds a lock)
    drop(r);
    let mut r = open(AskKind::Time, "25:99");
    r.h.click("ask-ok");
    assert!(r.submitted().is_empty(), "no time, nothing is sent");
    assert!(r.h.has("ask-f-start-problem"));
}

#[test]
fn pictures() {
    let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
        || std::env::temp_dir().join(format!("fs-app-when-{}", std::process::id())),
        PathBuf::from,
    );
    std::fs::create_dir_all(&dir).unwrap();
    for (name, trigger) in [
        ("when-input-closed.png", None),
        (
            "when-input-month.png",
            Some("ask-f-start-0-when-day-trigger"),
        ),
        (
            "when-input-times.png",
            Some("ask-f-start-0-when-time-trigger"),
        ),
    ] {
        let mut r = open(AskKind::DateTime, "2026-12-15T10:00:00+01:00");
        if let Some(id) = trigger {
            r.h.click(id);
            r.h.settle();
        }
        let path = dir.join(name);
        let canvas = Canvas::new(SIZE.0 as u32, SIZE.1 as u32, r.h.app.styles());
        match draw_to_png(&canvas, |w, h| composed(&r.h.app, w, h), || {}, &path) {
            Err(RenderError::NoGraphics(why)) => eprintln!("skipped: {why}"),
            other => other.unwrap(),
        }
    }
    if std::env::var_os("FS_COMP_SHOTS").is_none() {
        let _ = std::fs::remove_dir_all(&dir);
    }
}

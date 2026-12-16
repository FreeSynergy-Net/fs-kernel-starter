//! "All day" in an open dialog: start and end become days while the flag is on and get their time back when it is off.
//!
//! Pattern: keines genau (nearest: Test Fixture) - one dialog, driven by clicks and keys, read at the host.
//!
//! Tests: layout and input like a window; the pictures where there is a graphics adapter (`FS_COMP_SHOTS=<dir>` keeps them).
#![allow(clippy::pedantic)]

#[path = "ask_common/mod.rs"]
mod ask_common;

use std::path::PathBuf;

use ask_common::menu_common::composed;
use ask_common::{Rig, rig};
use fs_components_form::ask::{AskField, AskGroup, AskItem, AskKind, CommandAsk};
use fs_components_form::form_write::WriteValue;
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;

const SIZE: (f32, f32) = (1000.0, 700.0);
const FLAG: &str = "ask-g0-f-all-day-0-flag-track";

/// The dialog of an appointment: `values` of a record (empty: a new one), the flag as it starts.
fn event(start: &str, end: &str, all_day: bool) -> CommandAsk {
    let moment = |name: &str, label: &str, value: &str| {
        let mut f = AskField::new(name, AskKind::DateTime, label);
        f.date_while = Some("all-day".to_owned());
        if !value.is_empty() {
            f.values = vec![WriteValue::Time(value.to_owned())];
        }
        AskItem::Field(f)
    };
    let mut flag = AskField::new("all-day", AskKind::Flag, "All day");
    flag.values = vec![WriteValue::Flag(all_day)];
    CommandAsk {
        title: "Appointment".to_owned(),
        items: vec![AskItem::Group(AskGroup {
            title: "When".to_owned(),
            hint: None,
            items: vec![
                moment("start", "Start", start),
                moment("end", "End", end),
                AskItem::Field(flag),
            ],
        })],
        confirm: None,
    }
}

fn open(start: &str, end: &str, all_day: bool) -> Rig {
    rig(event(start, end, all_day), StyleId::Admin, false, SIZE)
}

fn sent(r: &mut Rig) -> Vec<(String, WriteValue)> {
    r.h.click("ask-ok");
    let done = r.submitted();
    assert_eq!(done.len(), 1, "one submit");
    done[0]
        .iter()
        .map(|a| (a.name.clone(), a.value.clone()))
        .collect()
}

fn day(name: &str, d: &str) -> (String, WriteValue) {
    (name.to_owned(), WriteValue::Time(d.to_owned()))
}

fn flag(on: bool) -> (String, WriteValue) {
    ("all-day".to_owned(), WriteValue::Flag(on))
}

fn is_day(r: &Rig, name: &str) -> bool {
    let id = |part: &str| format!("ask-g0-f-{name}-0-{part}");
    let (year, time) = (r.h.has(&id("year")), r.h.has(&id("time")));
    assert_ne!(year, time, "{name}: one face at a time");
    year
}

const START: &str = "2026-12-15T10:00:00+01:00";
const END: &str = "2026-12-15T11:30:00+01:00";

#[test]
fn switched_on_the_days_are_sent_without_a_time() {
    let mut r = open(START, END, false);
    assert!(!is_day(&r, "start"));
    r.h.click(FLAG);
    r.h.settle();
    assert!(is_day(&r, "start") && is_day(&r, "end"));
    assert_eq!(
        sent(&mut r),
        vec![
            day("start", "2026-12-15"),
            day("end", "2026-12-15"),
            flag(true)
        ]
    );
}

#[test]
fn switched_on_and_off_the_times_and_offsets_come_back() {
    let mut r = open(START, END, false);
    r.h.click(FLAG);
    r.h.settle();
    r.h.click(FLAG);
    r.h.settle();
    assert!(!is_day(&r, "start"));
    assert!(
        r.h.has("ask-g0-f-start-0-aside"),
        "the offset is there again"
    );
    r.h.click("ask-ok");
    assert!(!r.h.has("ask-g0-f-start-problem"));
    assert!(
        r.submitted().iter().all(Vec::is_empty),
        "nothing changed, nothing is written: {:?}",
        r.submitted()
    );
}

#[test]
fn a_new_record_with_defaults_sends_them_unchanged_after_on_and_off() {
    let mut ask = event(START, END, false);
    let AskItem::Group(group) = &mut ask.items[0] else {
        panic!("the group of the times");
    };
    for item in &mut group.items {
        if let AskItem::Field(f) = item {
            f.default = std::mem::take(&mut f.values);
        }
    }
    let mut r = rig(ask, StyleId::Admin, false, SIZE);
    r.h.click(FLAG);
    r.h.settle();
    r.h.click(FLAG);
    r.h.settle();
    assert_eq!(
        sent(&mut r),
        vec![day("start", START), day("end", END), flag(false)]
    );
}

#[test]
fn a_day_typed_while_the_flag_is_on_meets_the_held_time() {
    let mut r = open("", "", false);
    r.type_into("ask-g0-f-start-0-time", "09:15");
    r.h.click(FLAG);
    r.h.settle();
    r.type_into("ask-g0-f-start-0-year", "2026");
    r.type_into("ask-g0-f-start-0-month", "12");
    r.type_into("ask-g0-f-start-0-day", "22");
    r.h.click(FLAG);
    r.h.settle();
    assert_eq!(
        sent(&mut r),
        vec![day("start", "2026-12-22T09:15:00")],
        "the flag ends as it started: it is not written"
    );
}

#[test]
fn typed_but_not_saved_times_survive_the_flag() {
    let mut r = open("", "", false);
    r.type_into("ask-g0-f-start-0-date", "2026-12-20");
    r.type_into("ask-g0-f-start-0-time", "09:15");
    r.h.click(FLAG);
    r.h.settle();
    r.h.click(FLAG);
    r.h.settle();
    assert_eq!(sent(&mut r), vec![day("start", "2026-12-20T09:15:00")]);
}

#[test]
fn an_all_day_record_starts_as_days_and_gets_no_made_up_time() {
    let mut r = open("2026-12-15", "2026-12-16", true);
    assert!(is_day(&r, "start") && is_day(&r, "end"));
    r.h.click(FLAG);
    r.h.settle();
    assert!(!is_day(&r, "start"));
    r.h.click("ask-ok");
    assert!(r.submitted().is_empty(), "a time is asked, not invented");
    assert!(r.h.has("ask-g0-f-start-problem"));
    r.type_into("ask-g0-f-start-0-time", "08:00");
    r.type_into("ask-g0-f-end-0-time", "09:00");
    assert_eq!(
        sent(&mut r),
        vec![
            day("start", "2026-12-15T08:00:00"),
            day("end", "2026-12-16T09:00:00"),
            flag(false)
        ]
    );
}

#[test]
fn pictures() {
    let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
        || std::env::temp_dir().join(format!("fs-app-allday-{}", std::process::id())),
        PathBuf::from,
    );
    std::fs::create_dir_all(&dir).unwrap();
    let mut r = open(START, END, false);
    for name in ["all-day-off.png", "all-day-on.png"] {
        let path = dir.join(name);
        let canvas = Canvas::new(SIZE.0 as u32, SIZE.1 as u32, r.h.app.styles());
        match draw_to_png(&canvas, |w, h| composed(&r.h.app, w, h), || {}, &path) {
            Err(RenderError::NoGraphics(why)) => eprintln!("skipped: {why}"),
            other => other.unwrap(),
        }
        r.h.click(FLAG);
        r.h.settle();
    }
    if std::env::var_os("FS_COMP_SHOTS").is_none() {
        let _ = std::fs::remove_dir_all(&dir);
    }
}

//! The calendar dialog as a window of a program sees it: the host installs only the shell's sheet and gives no sentences for the field
//! keys. The yes/no field has a switch to be seen, no key is read, the offset of a time stands beside its field and stays in the value.
//!
//! Pattern: keines genau (nearest: Test Fixture) - one dialog, opened as the host opens it. Pictures: `FS_COMP_SHOTS=<dir>` keeps them.
//!
//! Tests: layout and input like a window; the picture where there is a graphics adapter.
#![allow(clippy::pedantic)]

#[path = "ask_common/mod.rs"]
mod ask_common;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ask_common::menu_common::composed;
use ask_common::{Harness, sheet};
use blinc_layout::div::div;
use fs_components_app::{AppWidget, AskEnv, AskSlot, Element, Screen, Surface, open_ask};
use fs_components_fields::Look;
use fs_components_form::ask::{AskField, AskGroup, AskItem, AskKind, CommandAsk};
use fs_components_form::form_write::{WriteArg, WriteValue};
use fs_components_form::overlays::AskRequest;
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;

const SIZE: (f32, f32) = (1000.0, 760.0);

/// A page with nothing but the tokens of the style: what belongs to the dialog comes from the shell.
struct Bare(String);

impl Surface for Bare {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        Box::new(div().id("page").w(width).h(height))
    }

    fn styles(&self) -> String {
        format!("{}{}", fs_components_widgets::styles(), self.0)
    }
}

fn edit_event() -> CommandAsk {
    let field = |name: &str, kind, label: &str, value: Option<WriteValue>| {
        let mut f = AskField::new(name, kind, label);
        f.default = value.into_iter().collect();
        AskItem::Field(f)
    };
    let time = |t: &str| Some(WriteValue::Time(t.to_owned()));
    CommandAsk {
        title: "Edit".to_owned(),
        items: vec![
            AskItem::Group(AskGroup {
                title: "When".to_owned(),
                hint: None,
                items: vec![
                    field(
                        "start",
                        AskKind::DateTime,
                        "Start",
                        time("2026-12-15T10:00:00+01:00"),
                    ),
                    field("end", AskKind::DateTime, "End", time("2026-12-15")),
                    field(
                        "all-day",
                        AskKind::Flag,
                        "All day",
                        Some(WriteValue::Flag(false)),
                    ),
                ],
            }),
            field("note", AskKind::Multiline, "Note", None),
        ],
        confirm: None,
    }
}

struct Open {
    h: Harness,
    slot: AskSlot,
    sent: Arc<Mutex<Vec<Vec<WriteArg>>>>,
}

impl Drop for Open {
    fn drop(&mut self) {
        self.slot.close();
    }
}

fn open() -> Open {
    let page = Arc::new(Bare(sheet(StyleId::Admin)));
    let app = AppWidget::new("Calendar", vec![Screen::new("a", "A", page)]).unwrap();
    let mut h = Harness::new(app, SIZE.0, SIZE.1);
    let sent = Arc::new(Mutex::new(Vec::new()));
    let keep = Arc::clone(&sent);
    let slot = AskSlot::default();
    let req = AskRequest {
        origin: "row-1".to_owned(),
        ask: edit_event(),
        on_submit: Arc::new(move |args| {
            keep.lock().unwrap().push(args);
            Ok(())
        }),
        on_cancel: Arc::new(|| {}),
    };
    let env = AskEnv::new(Look::new(StyleId::Admin, false));
    let focus: fs_components_widgets::focus::FocusTo = Arc::new(|_: &str| {});
    open_ask(&req, &env, &focus, &slot);
    h.rebuild();
    h.settle();
    Open { h, slot, sent }
}

#[test]
fn the_yes_no_field_has_a_switch_to_be_seen() {
    let r = open();
    let (_, _, w, h) = r.h.bounds("ask-g0-f-all-day-0-flag-track");
    assert!(w >= 20.0 && h >= 10.0, "the track is {w}x{h}");
}

#[test]
fn the_offset_stands_beside_the_time_and_is_said() {
    let r = open();
    assert!(r.h.has("ask-g0-f-start-0-aside"));
    assert!(!r.h.has("ask-g0-f-end-0-aside"));
}

#[test]
fn a_typed_end_and_the_switch_are_sent() {
    let mut r = open();
    r.h.click("ask-g0-f-end-0-time");
    for ch in "11:00".chars() {
        r.h.tree
            .broadcast_text_input_event(ch, false, false, false, false);
        r.h.frame();
    }
    r.h.click("ask-g0-f-all-day-0-flag-track");
    r.h.click("ask-ok");
    let sent = r.sent.lock().unwrap().clone();
    let said = format!("{sent:?}");
    assert!(said.contains("2026-12-15T11:00:00\""), "{said}");
    assert!(!said.contains("2026-12-15T10:00:00\""), "{said}");
    assert!(said.contains("Flag(true)"), "{said}");
}

#[test]
fn picture() {
    let r = open();
    let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
        || std::env::temp_dir().join(format!("fs-app-cal-{}", std::process::id())),
        PathBuf::from,
    );
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("cal-dialog.png");
    let canvas = Canvas::new(SIZE.0 as u32, SIZE.1 as u32, r.h.app.styles());
    match draw_to_png(&canvas, |w, h| composed(&r.h.app, w, h), || {}, &path) {
        Err(RenderError::NoGraphics(why)) => eprintln!("skipped: {why}"),
        other => other.unwrap(),
    }
    if std::env::var_os("FS_COMP_SHOTS").is_none() {
        let _ = std::fs::remove_file(&path);
    }
}

#[test]
fn the_offset_stays_in_the_value() {
    let say = Arc::new(fs_components_fields::KeysAsText);
    let look = Look::new(StyleId::Admin, false);
    let input =
        fs_components_fields::FieldInput::new(fs_components_fields::Kind::DateTime, look, say)
            .value("2026-12-15T10:00:00+01:00");
    assert_eq!(input.text(), "2026-12-15T10:00:00+01:00");
}

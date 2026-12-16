//! A number field of the command dialog counts: arrows beside it and Up / Down in it, inside the declared `min`, `max` and step;
//! typed input stays allowed and is checked.
//!
//! Pattern: keines genau (nearest: Test Fixture) - one dialog, opened as the host opens it. Pictures: `FS_COMP_SHOTS=<dir>` keeps them.
//!
//! Tests: layout and input like a window; the picture where there is a graphics adapter.
//!
//! Mutants (each makes a test here red): a number is a plain line again (`the_arrows_and_the_keys_count_a_number`); the declared
//! ends are not given to the field (`the_arrows_and_the_keys_count_a_number`); the step is not given
//! (`one_step_goes_as_far_as_declared`); the up arrow counts down (`the_arrows_and_the_keys_count_a_number`).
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

// the priority of a module parameter reads `"type": "number", "min": 0, "max": 9`
const SIZE: (f32, f32) = (700.0, 500.0);
const UP: u32 = 38;
const DOWN: u32 = 40;

fn number(name: &str, kind: AskKind, label: &str, step: Option<f64>, now: &str) -> AskItem {
    let mut f = AskField::new(name, kind, label);
    f.min = Some(0.0);
    f.max = Some(9.0);
    f.step = step;
    if !now.is_empty() {
        f.values = vec![WriteValue::Text(now.to_owned())];
    }
    AskItem::Field(f)
}

fn open(items: Vec<AskItem>, style: StyleId, dark: bool) -> Rig {
    let ask = CommandAsk {
        title: "Edit".to_owned(),
        items,
        confirm: None,
    };
    rig(ask, style, dark, SIZE)
}

fn sent(r: &Rig) -> Vec<WriteValue> {
    r.submitted()
        .last()
        .expect("submitted")
        .iter()
        .map(|a| a.value.clone())
        .collect()
}

/// One dialog per case: a rig holds the harness until it is dropped.
fn counted(kind: AskKind, gesture: impl FnOnce(&mut Rig)) -> Vec<WriteValue> {
    let mut r = open(
        vec![number("p", kind, "Priority", None, "")],
        StyleId::Admin,
        false,
    );
    gesture(&mut r);
    r.h.click("ask-ok");
    sent(&r)
}

#[test]
fn the_arrows_and_the_keys_count_a_number() {
    for kind in [AskKind::Number, AskKind::Integer] {
        let arrows = counted(kind.clone(), |r| {
            for part in ["up", "up", "up", "down"] {
                r.h.click(&format!("ask-f-p-0-{part}"));
            }
        });
        assert_eq!(arrows, [WriteValue::Number(2.0)], "{kind:?} arrows");
        let top = counted(kind.clone(), |r| {
            r.type_into("ask-f-p-0-number", "8");
            for _ in 0..3 {
                r.press(UP);
            }
        });
        assert_eq!(top, [WriteValue::Number(9.0)], "{kind:?} stops at max");
        let bottom = counted(kind.clone(), |r| {
            r.type_into("ask-f-p-0-number", "1");
            r.press(DOWN);
            r.press(DOWN);
        });
        assert_eq!(bottom, [WriteValue::Number(0.0)], "{kind:?} stops at min");
    }
}

#[test]
fn one_step_goes_as_far_as_declared() {
    let mut r = open(
        vec![number("p", AskKind::Number, "Hours", Some(0.5), "2")],
        StyleId::Admin,
        false,
    );
    r.h.click("ask-f-p-0-up");
    r.h.click("ask-ok");
    assert_eq!(sent(&r), [WriteValue::Number(2.5)]);
}

#[test]
fn typed_input_is_still_checked() {
    for bad in ["12", "2,5", "x"] {
        let mut r = open(
            vec![number("p", AskKind::Number, "Priority", None, "")],
            StyleId::Admin,
            false,
        );
        r.type_into("ask-f-p-0-number", bad);
        r.h.click("ask-ok");
        assert!(
            r.submitted().is_empty() && r.h.has("ask-f-p-problem"),
            "`{bad}` is not sent"
        );
    }
}

#[test]
fn picture() {
    let items = || {
        vec![
            number("p", AskKind::Number, "Priority", None, "3"),
            number("n", AskKind::Integer, "Count", None, ""),
        ]
    };
    for (style, dark) in [(StyleId::Admin, false), (StyleId::Simple, true)] {
        let r = open(items(), style, dark);
        let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
            || std::env::temp_dir().join(format!("fs-app-steps-{}", std::process::id())),
            PathBuf::from,
        );
        std::fs::create_dir_all(&dir).unwrap();
        let tone = if dark { "dark" } else { "light" };
        let path = dir.join(format!("ask-number-steps-{}-{tone}.png", style.name()));
        let canvas = Canvas::new(SIZE.0 as u32, SIZE.1 as u32, r.h.app.styles());
        match draw_to_png(&canvas, |w, h| composed(&r.h.app, w, h), || {}, &path) {
            Err(RenderError::NoGraphics(why)) => eprintln!("skipped: {why}"),
            other => other.unwrap(),
        }
        if std::env::var_os("FS_COMP_SHOTS").is_none() {
            let _ = std::fs::remove_file(&path);
        }
    }
}

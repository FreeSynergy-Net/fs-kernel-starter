//! The button "set" of an empty line of the frame at the side: it runs the host's command that asks for the field; where no command
//! does, it is drawn disabled ("not finished yet") and sends nothing.
//!
//! Mutants (each makes the named test fail):
//! M1 the button has no `on_click` -> `set_asks_the_hosts_question_and_sends_the_answer`;
//! M2 every empty line is disabled (`fill` of `FormDetail` is `None`, or the view mounts without `filled_by`) -> the same test;
//! M3 the disabled wrapper is left out -> `a_line_no_command_asks_for_is_disabled_and_sends_nothing`;
//! M4 the first menu line is taken whatever it asks -> the same test;
//! M5 a locked line, a locked field or a hidden field counts -> `a_lock_or_a_hidden_field_is_not_a_way_to_fill`;
//! M6 only the channel name is matched, not the module field -> `set_asks_the_hosts_question_and_sends_the_answer` (`notes`);
//! M7 the elements of a frame keep the grey text -> `an_empty_element_is_a_button_too`;
//! M8 two fields under one shown name take the first -> `one_name_for_two_fields_is_never_guessed`.
//!
//! Pattern: none (tests).
#![allow(clippy::pedantic)]

mod board_common;
mod detail_set_host;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use board_common::Rig;
use detail_set_host::{Host, Lock, input, opened, state};
use fs_components_core::form_write::WriteArg;
use fs_components_core::row_commands::FireRow;
use fs_components_fields::Say;
use fs_components_kanban::{
    BoardBench, Card, Column, DetailContent, DetailFrame, FieldSlot, Fill, FormDetail, FormSource,
    Labels, MemoryBoard,
};
use fs_components_render::{Canvas, RenderError, draw_to_png};

const DUE: &str = "fs-board-detail-set-0";
const ASSIGNEE: &str = "fs-board-detail-set-1";
const DESCRIPTION: &str = "fs-board-detail-set-2";

#[test]
fn set_asks_the_hosts_question_and_sends_the_answer() {
    let host = Host::new(Lock::No);
    let (mut rig, _view, asked) = opened(host.clone());
    for (n, id) in [DUE, DESCRIPTION].into_iter().enumerate() {
        assert_eq!(state(&rig, id), None, "{id} is live");
        rig.click(id);
        let req = asked.0.lock().unwrap()[n].clone();
        assert_eq!(
            (req.origin.as_str(), req.ask.title.as_str()),
            (id, "Edit task")
        );
    }
    assert!(host.fired.lock().unwrap().is_empty(), "asked first");
    let req = asked.0.lock().unwrap()[0].clone();
    (req.on_submit)(vec![WriteArg::text("due", "2026-12-24")]).unwrap();
    assert_eq!(*host.fired.lock().unwrap(), ["task.edit:b:true:1"]);
}

#[test]
fn a_line_no_command_asks_for_is_disabled_and_sends_nothing() {
    let host = Host::new(Lock::No);
    let (mut rig, _view, asked) = opened(host.clone());
    assert_eq!(state(&rig, ASSIGNEE).as_deref(), Some("unsupported"));
    rig.click(ASSIGNEE);
    assert!(asked.0.lock().unwrap().is_empty());
    assert!(host.fired.lock().unwrap().is_empty());
}

#[test]
fn a_lock_or_a_hidden_field_is_not_a_way_to_fill() {
    for lock in [Lock::Line, Lock::Field, Lock::Hidden] {
        let (rig, _view, _) = opened(Host::new(lock));
        for id in [DUE, ASSIGNEE, DESCRIPTION] {
            assert_eq!(state(&rig, id).as_deref(), Some("unsupported"), "{id}");
        }
    }
}

#[test]
fn one_name_for_two_fields_is_never_guessed() {
    // the host words every line the same: due (writable) and assignee (not) cannot be told apart
    let say: Arc<dyn Say> = Arc::new(|_: &str| "Same".to_owned());
    let host = Host::new(Lock::No);
    let source = Arc::new(FormSource::new(input(), host.clone(), say.clone()));
    let detail =
        FormDetail::new(source, say).filled_by(FireRow::new(host, Arc::new(str::to_owned)));
    assert!(detail.fill("b", "Same").is_none());
}

/// A program's own content with two empty elements: it fills only the first.
struct Elements(Arc<Mutex<Vec<String>>>);

impl DetailContent for Elements {
    fn frame(&self, _: &str) -> Option<DetailFrame> {
        let slot = || FieldSlot::unset("field-integer", "label.count");
        DetailFrame::new("t")
            .element("Count", slot())
            .and_then(|f| f.element("Other", slot()))
            .ok()
    }

    fn fill(&self, card: &str, name: &str) -> Option<Fill> {
        let (log, line) = (self.0.clone(), format!("{card}:{name}"));
        (name == "Count").then(|| -> Fill {
            Arc::new(move |origin: &str| log.lock().unwrap().push(format!("{line}@{origin}")))
        })
    }
}

#[test]
fn an_empty_element_is_a_button_too() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut column = Column::new("todo", "To do");
    column.cards = vec![Card::new("a", "A")];
    let bench = BoardBench::new(Arc::new(MemoryBoard::new(vec![column])), Labels::default())
        .id("B")
        .detail(Arc::new(Elements(log.clone())));
    let mut rig = Rig::new(bench, 1100.0, 640.0);
    rig.bench.open("a");
    rig.rebuild();
    assert_eq!(state(&rig, "B-detail-element-0-set"), None);
    assert_eq!(
        state(&rig, "B-detail-element-1-set").as_deref(),
        Some("unsupported")
    );
    rig.click("B-detail-element-1-set");
    rig.click("B-detail-element-0-set");
    assert_eq!(*log.lock().unwrap(), ["a:Count@B-detail-element-0-set"]);
}

#[test]
fn both_states_are_drawn_to_a_picture() {
    let (_rig, view, _) = opened(Host::new(Lock::No));
    let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
        || std::env::temp_dir().join(format!("fs-detail-set-{}", std::process::id())),
        PathBuf::from,
    );
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("board-detail-set-light.png");
    let canvas = Canvas::new(1100, 640, fs_components_kanban::styles());
    match draw_to_png(&canvas, move |w, h| view.build(w, h), || {}, &path) {
        Err(RenderError::NoGraphics(why)) => eprintln!("skipped: {why}"),
        other => {
            other.unwrap();
            if std::env::var_os("FS_COMP_SHOTS").is_none() {
                std::fs::remove_file(&path).unwrap();
            }
        }
    }
}

//! The view of the block `toolbar`: one button per command line of the place; a press goes to the host as that line, about no record.
//!
//! Mutants (each must turn a test red):
//! - a locked line is left out or pressable, or its reason is lost -> `a_locked_line_stays_and_says_why`
//! - a press fires another command, a record, or nothing          -> `a_press_fires_the_line_about_no_record`
//! - the "..." of a line that asks for fields is dropped          -> `a_locked_line_stays_and_says_why`
//! - the bar keeps old buttons after the host's lines changed     -> `a_press_fires_the_line_about_no_record`
//! - the mounted bar stops listening to the choice of the page   -> `the_bar_listens_to_the_page_while_it_is_there`

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::{
    FormWrite, Gesture, WriteArg, WriteDone, WriteRefused, trigger,
};
use fs_components_core::keys::Key;
use fs_components_core::menu::{Asks, MenuLine};
use fs_components_core::page_scope::{PageScope, ScopeListener, Subscription};
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_widgets::disabled::Why;
use fs_components_widgets::toolbar::form_view::{View, items};
use fs_components_words::Locale;

/// What was fired: the trigger, the entry and the record.
type Fired = (String, Option<String>, Option<String>);

#[derive(Default)]
struct Host {
    lines: Mutex<Vec<MenuLine>>,
    fired: Mutex<Vec<Fired>>,
}

impl FormWrite for Host {
    fn can(&self, _: &str, _: Option<&str>) -> bool {
        false
    }

    fn send(&self, _: &str, _: Option<&str>, _: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new("locked"))
    }

    fn menu_lines(&self, record: Option<&str>) -> Vec<MenuLine> {
        assert_eq!(record, None, "a toolbar is about no record of its own");
        self.lines
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn fire(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        _: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.fired
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((
                gesture.trigger.to_owned(),
                gesture.entry.map(str::to_owned),
                record.map(str::to_owned),
            ));
        Ok(WriteDone::default())
    }
}

fn line(entry: &str, label: &str) -> MenuLine {
    let mut line = MenuLine::plain(entry.to_owned());
    label.clone_into(&mut line.label);
    line
}

fn empty() -> FormInput {
    FormInput {
        form: "rows@1.0.0".to_owned(),
        rows: Vec::new(),
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

#[test]
fn a_locked_line_stays_and_says_why() {
    let lines = [
        line("person.create", "Add").asking(Asks::Fields),
        line("person.update", "Edit").locked(WriteRefused::new("nothing-chosen")),
        line("person.merge", "Merge").locked(WriteRefused::new("unsupported")),
    ];
    let got = items(&lines, &|key| match key {
        "menu.refused.nothing-chosen" => "Choose an entry first.".to_owned(),
        other => other.to_owned(),
    });
    assert_eq!(got.len(), 3);
    assert_eq!(got[0].label, "Add\u{2026}");
    assert!(!got[0].disabled);
    assert!(got[1].disabled);
    assert_eq!(
        got[1].why,
        Some(Why::Now("Choose an entry first.".to_owned()))
    );
    assert_eq!(got[2].why, Some(Why::Unsupported));
}

#[test]
fn a_press_fires_the_line_about_no_record() {
    common::init_runtime();
    let host = Arc::new(Host::default());
    *host.lines.lock().unwrap_or_else(PoisonError::into_inner) = vec![line("person.create", "Add")];
    let ctx = DrawCtx::new(
        fs_components_core::form_view::PlaceInfo::default(),
        (StyleId::Admin, false),
        Arc::new(|k: &str| k.to_owned()),
        Locale::english(),
        host.clone(),
        Arc::new(empty),
    );
    let bar = View.mount(empty(), ctx);
    assert!(bar.key(Key::Enter), "the bar takes Enter");
    *host.lines.lock().unwrap_or_else(PoisonError::into_inner) =
        vec![line("person.update", "Edit")];
    assert!(bar.key(Key::Enter), "the new line is there");
    let fired = host.fired.lock().unwrap_or_else(PoisonError::into_inner);
    let menu = |entry: &str| (trigger::MENU.to_owned(), Some(entry.to_owned()), None);
    assert_eq!(*fired, [menu("person.create"), menu("person.update")]);
}

/// A scope that counts who listens.
#[derive(Debug, Default)]
struct Counted(Arc<AtomicUsize>);

impl PageScope for Counted {
    fn chosen(&self, _: &str) -> Option<String> {
        None
    }

    fn choose(&self, _: &str, _: Option<&str>) {}

    fn listen(&self, _: ScopeListener) -> Subscription {
        let count = Arc::clone(&self.0);
        count.fetch_add(1, Ordering::SeqCst);
        Subscription::new(move || {
            count.fetch_sub(1, Ordering::SeqCst);
        })
    }
}

#[test]
fn the_bar_listens_to_the_page_while_it_is_there() {
    common::init_runtime();
    let listening = Arc::new(AtomicUsize::new(0));
    let ctx = DrawCtx::new(
        fs_components_core::form_view::PlaceInfo::default(),
        (StyleId::Admin, false),
        Arc::new(|k: &str| k.to_owned()),
        Locale::english(),
        Arc::new(Host::default()),
        Arc::new(empty),
    )
    .with_page_scope(Arc::new(Counted(Arc::clone(&listening))));
    let bar = View.mount(empty(), ctx);
    assert_eq!(listening.load(Ordering::SeqCst), 1);
    drop(bar);
    assert_eq!(listening.load(Ordering::SeqCst), 0);
}

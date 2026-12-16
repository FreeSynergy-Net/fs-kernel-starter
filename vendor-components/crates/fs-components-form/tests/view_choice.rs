//! The one holder of the view of a window, and which choice a place gets.
use std::sync::{Arc, Mutex};

use fs_components_form::form_read::FormInput;
use fs_components_form::form_view::{DrawCtx, PlaceInfo};
use fs_components_form::form_write::NoWrite;
use fs_components_form::load_state::Load;
use fs_components_form::view_choice::{ViewChoice, ViewName};
use fs_components_styles::StyleId;
use fs_components_words::Locale;
use fs_types::contract_name::check_name;
use fs_types::{CheckedName, TypeProblem};

fn view(word: &str) -> ViewName {
    ViewName::parse(word).expect("a view word")
}

#[test]
fn a_view_name_keeps_the_one_word_rule() {
    let faults = check_name::<ViewName>(
        &["month", "week-numbers", "files.details"],
        &[
            ("Month", TypeProblem::Character),
            ("two words", TypeProblem::Character),
            ("1st", TypeProblem::Character),
        ],
    );
    assert_eq!(faults, []);
}

#[test]
fn show_tells_the_listeners_once_per_change_and_refuses_what_is_not_offered() {
    let choice = ViewChoice::new(vec![view("month"), view("week")], view("month"));
    let heard = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&heard);
    let subscription = choice.listen(Arc::new(move |v: &ViewName| {
        log.lock().unwrap().push(v.to_string());
    }));
    choice.show(&view("week")).unwrap();
    choice.show(&view("week")).unwrap();
    let refused = choice.show(&view("gantt")).unwrap_err();
    assert_eq!(refused.view, view("gantt"));
    assert_eq!(choice.current(), view("week"));
    assert_eq!(*heard.lock().unwrap(), ["week"]);
    drop(subscription);
    choice.show(&view("month")).unwrap();
    assert_eq!(*heard.lock().unwrap(), ["week"]);
}

#[test]
fn a_listener_that_shows_another_view_leaves_no_later_listener_with_the_old_one() {
    let choice = Arc::new(ViewChoice::new(
        vec![view("month"), view("week")],
        view("month"),
    ));
    let back = Arc::downgrade(&choice);
    let _first = choice.listen(Arc::new(move |v: &ViewName| {
        if *v == view("week") {
            back.upgrade().unwrap().show(&view("month")).unwrap();
        }
    }));
    let heard = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&heard);
    let _later = choice.listen(Arc::new(move |v: &ViewName| {
        log.lock().unwrap().push(v.to_string());
    }));
    choice.show(&view("week")).unwrap();
    assert_eq!(choice.current(), view("month"));
    assert_eq!(*heard.lock().unwrap(), ["month"]);
}

#[test]
fn the_start_is_always_a_view_and_a_fixed_choice_has_only_it() {
    let choice = ViewChoice::new(vec![view("week")], view("day"));
    assert_eq!(choice.views(), [view("day"), view("week")]);
    let fixed = ViewChoice::fixed(view("month"));
    assert_eq!(fixed.views(), [view("month")]);
    assert!(fixed.show(&view("week")).is_err());
}

fn ctx(place: PlaceInfo) -> DrawCtx {
    DrawCtx::new(
        place,
        (StyleId::Admin, false),
        Arc::new(str::to_owned),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new(|| FormInput {
            form: "bars-in-time@1.0.0".to_owned(),
            rows: Vec::new(),
            channels: Vec::new(),
            may: Vec::new(),
            load: Load::Ready,
            heads: None,
        }),
    )
}

#[test]
fn a_place_follows_the_window_unless_it_fixes_a_view() {
    let window = Arc::new(ViewChoice::new(
        vec![view("month"), view("week")],
        view("week"),
    ));
    let free = ctx(PlaceInfo::default()).with_view_choice(Arc::clone(&window));
    assert!(free.follows_window_view());
    assert!(Arc::ptr_eq(&free.view_choice(&view("month")), &window));

    let pinned = ctx(PlaceInfo::default().with_view("month")).with_view_choice(window);
    assert!(!pinned.follows_window_view());
    let own = pinned.view_choice(&view("day"));
    assert_eq!(own.views(), [view("month")]);

    let alone = ctx(PlaceInfo::default());
    assert!(!alone.follows_window_view());
    assert_eq!(alone.view_choice(&view("day")).current(), view("day"));
}

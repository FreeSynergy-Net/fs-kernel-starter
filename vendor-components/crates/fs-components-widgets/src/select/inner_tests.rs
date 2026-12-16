//! Blinc 3.4 disposes the scope of a merged build at once or at the next merge: what the control keeps must not belong to it.
//!
//! The mark of an AI in the lists of a select (mutants: `listed` uses `item` for all; `option` keeps the plain row or label;
//! `mode` keeps `Suggest` for actors).
//!
//! Pattern: none (tests) — draw inside a scope of its own, dispose it as the window does, then read what the control keeps.

use std::sync::{Arc, Mutex};

use blinc_core::owner::Owner;
use blinc_core::reactive::global_graph;
use blinc_core::{BlincContextState, HookState};
use blinc_layout::div::{ElementBuilder, div};
use blinc_layout::widgets::overlay_stack::OverlayHandle;
use fs_components_core::actor_mark::Mark;
use fs_components_core::form_read::FormRow;
use fs_components_core::form_view::{DrawCtx, PlaceInfo};
use fs_components_core::form_write::NoWrite;
use fs_components_styles::StyleId;
use fs_components_words::Locale;

use super::{Act, Inner, Plain};
use crate::disabled::Labels as Reasons;
use crate::dropdown::{Entry as Line, dropdown, panel};
use crate::select::option_lines::{listed, option};
use crate::select::{Entry, Labels, Mode, Props, State};

fn init() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if !BlincContextState::is_initialized() {
            BlincContextState::init(
                global_graph(),
                Arc::new(Mutex::new(HookState::new())),
                Arc::new(std::sync::atomic::AtomicBool::new(false)),
            );
        }
        blinc_theme::ThemeState::init(
            fs_components_render::host_theme_bundle(),
            blinc_theme::ColorScheme::Light,
        );
    });
}

#[test]
fn the_list_of_several_choices_keeps_its_signal_when_the_build_is_discarded() {
    init();
    let mut state = State::new(
        vec![Entry::new("urn:1", "One"), Entry::new("urn:2", "Two")],
        Props::default().multiple(true),
    );
    state.toggle("urn:2");
    let nothing: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let act = Act {
        pick: Arc::clone(&nothing),
        tick: Arc::clone(&nothing),
        typed: nothing,
        create: None,
    };
    let plain = Plain::new();
    let build = Owner::default();
    build.run(|| plain.draw(None, "s", &state, &Labels::default(), &act));
    build.dispose();
    let key = format!("{}_values", plain.slot.key());
    let values = BlincContextState::get().use_signal_keyed(&key, Vec::<String>::new);
    assert_eq!(values.try_get(), Some(vec!["urn:2".to_owned()]));
    values.set(vec!["urn:1".to_owned()]);
    assert_eq!(values.try_get(), Some(vec!["urn:1".to_owned()]));
}

/// Two options, the first one an AI.
fn with_an_ai(props: Props) -> State {
    let ctx = DrawCtx::new(
        PlaceInfo::default(),
        (StyleId::Admin, false),
        Arc::new(str::to_owned),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new(|| unreachable!("nothing is read again")),
    );
    let ai = Mark::of(&FormRow::of("urn:1", &[("mark", "core.ai")]), &ctx);
    State::new(
        vec![
            Entry::new("urn:1", "Helper").with_mark(ai),
            Entry::new("urn:2", "Ada"),
        ],
        props,
    )
}

fn has_mark(element: &dyn ElementBuilder) -> bool {
    element
        .element_classes()
        .iter()
        .any(|c| &**c == "fs-actor-mark")
        || element.children_builders().iter().any(|c| has_mark(&**c))
}

#[test]
fn every_list_of_a_select_shows_the_mark_of_an_ai() {
    init();
    let nothing: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let act = Act {
        pick: Arc::clone(&nothing),
        tick: Arc::clone(&nothing),
        typed: nothing,
        create: None,
    };
    // one choice: the lines of the open list
    let state = with_an_ai(Props::default());
    let menu = listed(dropdown(|_| div()), &state, &act);
    assert!(matches!(menu.entries()[0], Line::Marked { .. }));
    assert!(matches!(menu.entries()[1], Line::Line { .. }));
    let panel = panel::build(
        menu.entries(),
        "p",
        (260.0, 70.0),
        false,
        (OverlayHandle::from_raw(0), &Reasons::default()),
    );
    assert!(has_mark(&panel));
    // several choices: the row, and the word in the name Blinc shows closed
    let several = with_an_ai(Props::default().multiple(true));
    let row = option("s", &several, &several.entries()[0]);
    assert_eq!(row.label, "Helper (AI)");
    assert!(has_mark(&(row.content.expect("our row"))()));
    let plain = option("s", &several, &several.entries()[1]);
    assert_eq!(plain.label, "Ada");
    assert!(!has_mark(&(plain.content.expect("our row"))()));
}

#[test]
fn a_typed_name_cannot_carry_a_mark_so_actors_are_picked_from_the_list() {
    let suggest = Props::default().suggest(true);
    assert_eq!(with_an_ai(suggest).mode(), Mode::Single);
    let plain = State::new(
        vec![Entry::new("urn:1", "One"), Entry::new("urn:2", "Two")],
        suggest,
    );
    assert_eq!(plain.mode(), Mode::Suggest);
}

/// How many elements of the tree are tab stops, and whether each of them takes key presses.
fn tab_stops(element: &dyn ElementBuilder, out: &mut Vec<bool>) {
    if element
        .element_classes()
        .iter()
        .any(|c| &**c == "tabindex=0")
    {
        out.push(
            element
                .event_handlers()
                .is_some_and(|h| h.has_handler(blinc_core::events::event_types::KEY_DOWN)),
        );
    }
    for child in element.children_builders() {
        tab_stops(&**child, out);
    }
}

#[test]
fn a_closed_select_has_one_tab_stop_and_it_takes_the_arrow_keys() {
    init();
    let nothing: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let act = Act {
        pick: Arc::clone(&nothing),
        tick: Arc::clone(&nothing),
        typed: nothing,
        create: None,
    };
    let state = with_an_ai(Props::default());
    let build = Owner::default();
    let control = build.run(|| Plain::new().draw(None, "s", &state, &Labels::default(), &act));
    let mut stops = Vec::new();
    tab_stops(&control, &mut stops);
    assert_eq!(
        stops,
        [true],
        "ONE tab stop, the trigger, and it has the key hook"
    );
    build.dispose();
}

#[test]
fn down_and_up_on_the_trigger_pick_the_next_and_the_previous_option() {
    use fs_components_core::keys::{Key, KeyEvent};
    let picked = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&picked);
    let pick: Arc<dyn Fn(&str) + Send + Sync> =
        Arc::new(move |iri| log.lock().unwrap().push(iri.to_owned()));
    let mut state = with_an_ai(Props::default());
    state.choose("urn:1");
    let hook = super::arrows(state, pick);
    assert!(hook(KeyEvent::new(Key::Down)));
    assert!(!hook(KeyEvent::new(Key::Up)), "nothing before the first");
    assert!(!hook(KeyEvent::new(Key::Enter)));
    assert_eq!(*picked.lock().unwrap(), ["urn:2"]);
}

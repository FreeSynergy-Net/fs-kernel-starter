//! The attribute `at-start` of the block `select`, mounted as the host does it: with `first` several records and an empty page scope
//! give the first one, once; the default `none` chooses nothing.
//!
//! Pattern: Strategy under test (`FirstRecord`, `Unchosen`); a memory scope with a listener records what the page was told.

#![allow(clippy::pedantic)]

mod select_removal_rig;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteDone, WriteRefused};
use fs_components_core::page_scope::{MemoryScope, PageScope, Subscription};
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_widgets::select::at_start_named;
use fs_components_widgets::select::form_view::View;
use fs_components_words::Locale;
use select_removal_rig::{SCOPE, entries, input};

type Seen = Arc<Mutex<Vec<Option<String>>>>;

/// A page scope and what it was told.
fn page() -> (MemoryScope, Seen, Subscription) {
    let scope = MemoryScope::default();
    let seen = Seen::default();
    let heard = Arc::clone(&seen);
    let guard = scope.listen(Arc::new(move |_, iri| {
        heard.lock().unwrap().push(iri.map(str::to_owned));
    }));
    (scope, seen, guard)
}

/// A host whose permission to create can change.
struct May(Arc<AtomicBool>);

impl FormWrite for May {
    fn can(&self, _channel: &str, _record: Option<&str>) -> bool {
        false
    }

    fn send(&self, _c: &str, _r: Option<&str>, _a: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new("unsupported"))
    }

    fn may_fire(&self, gesture: Gesture<'_>, _record: Option<&str>) -> Result<(), WriteRefused> {
        if self.0.load(Ordering::SeqCst) {
            Ok(())
        } else {
            Err(WriteRefused::unbound(gesture.trigger))
        }
    }
}

fn mount_as(
    set: &[(&str, &str)],
    first: FormInput,
    scope: &MemoryScope,
    may: &Arc<AtomicBool>,
) -> Box<dyn BlincMounted> {
    let mut place = fs_components_core::form_view::PlaceInfo::default().with_option("scope", SCOPE);
    for (name, value) in set {
        place = place.with_option(*name, *value);
    }
    let ctx = DrawCtx::new(
        place,
        (StyleId::Admin, false),
        Arc::new(|k| k.to_owned()),
        Locale::english(),
        Arc::new(May(Arc::clone(may))),
        Arc::new(|| input(&[])),
    );
    View::with_scope(Arc::new(scope.clone())).mount(first, ctx)
}

fn mount(set: &[(&str, &str)], keys: &[&str], scope: &MemoryScope) -> Box<dyn BlincMounted> {
    mount_as(set, input(keys), scope, &Arc::default())
}

fn chosen(scope: &MemoryScope) -> Option<String> {
    scope.chosen(SCOPE)
}

const FIRST: (&str, &str) = ("at-start", "first");

#[test]
fn two_records_at_start_the_first_is_chosen_and_the_page_is_told_once() {
    let (scope, seen, _guard) = page();
    let mounted = mount(&[FIRST], &["a", "b"], &scope);
    mounted.refresh(input(&["a", "b"]));
    assert_eq!(chosen(&scope).as_deref(), Some("a"));
    assert_eq!(*seen.lock().unwrap(), vec![Some("a".to_owned())]);
}

#[test]
fn a_choice_that_is_already_there_stays() {
    let (scope, _, _guard) = page();
    scope.choose(SCOPE, Some("c"));
    let _mounted = mount(&[FIRST], &["a", "b", "c"], &scope);
    assert_eq!(chosen(&scope).as_deref(), Some("c"));
}

#[test]
fn a_choice_that_is_there_while_the_source_is_read_stays() {
    let (scope, _, _guard) = page();
    scope.choose(SCOPE, Some("b"));
    let mut reading = input(&[]);
    reading.load = Load::Loading;
    let mounted = mount_as(&[FIRST], reading, &scope, &Arc::default());
    assert_eq!(chosen(&scope).as_deref(), Some("b"));
    mounted.refresh(input(&["a", "b"]));
    assert_eq!(chosen(&scope).as_deref(), Some("b"));
}

#[test]
fn a_page_that_started_empty_takes_the_first_when_records_arrive() {
    let (scope, _, _guard) = page();
    let mounted = mount(&[FIRST], &[], &scope);
    assert_eq!(chosen(&scope), None);
    mounted.refresh(input(&["a", "b"]));
    assert_eq!(chosen(&scope).as_deref(), Some("a"));
}

#[test]
fn only_the_start_a_later_removal_follows_after_removal() {
    let (scope, _, _guard) = page();
    let may = Arc::new(AtomicBool::new(false));
    let set = [FIRST, ("after-removal", "none")];
    let mounted = mount_as(&set, input(&["a", "b", "c"]), &scope, &may);
    assert_eq!(chosen(&scope).as_deref(), Some("a"));
    mounted.refresh(input(&["b", "c"]));
    mounted.refresh(input(&["b", "c"]));
    assert_eq!(chosen(&scope), None);
    // the host allows `create` now: the select is made again, the start is not
    may.store(true, Ordering::SeqCst);
    mounted.refresh(input(&["b", "c"]));
    assert_eq!(chosen(&scope), None);
}

#[test]
fn several_choices_are_no_page_scope() {
    let (scope, seen, _guard) = page();
    let mounted = mount(&[FIRST, ("multiple", "true")], &["a", "b"], &scope);
    mounted.refresh(input(&["a", "b"]));
    assert_eq!(chosen(&scope), None);
    assert!(seen.lock().unwrap().is_empty());
}

#[test]
fn the_default_none_chooses_nothing() {
    for set in [
        &[][..],
        &[("at-start", "none")],
        &[("at-start", "nonsense")],
    ] {
        let (scope, _, _guard) = page();
        let mounted = mount(set, &["a", "b"], &scope);
        mounted.refresh(input(&["a", "b"]));
        assert_eq!(chosen(&scope), None, "{set:?}");
    }
}

#[test]
fn the_words_of_the_attribute() {
    let options = entries(&["a", "b"]);
    assert_eq!(
        at_start_named("first").pick(None, &options).as_deref(),
        Some("a")
    );
    assert_eq!(at_start_named("first").pick(Some("gone"), &options), None);
    assert_eq!(at_start_named("none").pick(None, &options), None);
    assert_eq!(at_start_named("").name(), "none");
}

//! The records of a source as the names of a frame: the choice is the one a `select` makes, into the page scope.
//!
//! Tests: [`RecordNames`] over a memory page scope; no window.

#![allow(clippy::pedantic)]

mod select_removal_rig;

use std::sync::Arc;

use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::{FormWrite, WriteArg, WriteDone, WriteRefused};
use fs_components_core::named_children::NamedChildren;
use fs_components_core::page_scope::{MemoryScope, PageScope};
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_widgets::select::{ONE_CHILD, RecordNames};
use fs_components_words::Locale;
use select_removal_rig::{SCOPE, input};

struct ReadOnly;

impl FormWrite for ReadOnly {
    fn can(&self, _channel: &str, _record: Option<&str>) -> bool {
        false
    }

    fn send(&self, _c: &str, _r: Option<&str>, _a: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new("unsupported"))
    }
}

/// The place at `names`: its scope, and the first record at the start.
fn ctx() -> DrawCtx {
    let place = fs_components_core::form_view::PlaceInfo::default()
        .with_option("scope", SCOPE)
        .with_option("at-start", "first");
    DrawCtx::new(
        place,
        (StyleId::Admin, false),
        Arc::new(|k| k.to_owned()),
        Locale::english(),
        Arc::new(ReadOnly),
        Arc::new(|| input(&[])),
    )
}

#[test]
fn a_name_per_record_and_choosing_one_is_the_choice_of_the_page() {
    let scope = MemoryScope::default();
    let ctx = ctx();
    let page: Arc<dyn PageScope> = Arc::new(scope.clone());
    let names = RecordNames::new(&input(&["a", "b", "c"]), &ctx, &page);
    let keys = |n: &RecordNames| n.names().into_iter().map(|x| x.key).collect::<Vec<_>>();
    assert_eq!(keys(&names), ["a", "b", "c"]);
    assert_eq!(scope.chosen(SCOPE).as_deref(), Some("a"), "at-start");

    names.choose(Some("b"));
    assert_eq!(scope.chosen(SCOPE).as_deref(), Some("b"));
    // chosen elsewhere (a record just created, a menu)
    scope.choose(SCOPE, Some("c"));
    assert_eq!(names.chosen().as_deref(), Some("c"));

    // the chosen record is gone: after-removal (default: the first left)
    names.refresh(&input(&["a", "b"]));
    assert_eq!(keys(&names), ["a", "b"]);
    assert_eq!(scope.chosen(SCOPE).as_deref(), Some("a"));

    names.choose(None);
    assert_eq!((names.chosen(), scope.chosen(SCOPE)), (None, None));

    // Mutant: `children != 1` -> `children > 1`
    assert_eq!(RecordNames::lock_for(0), Some(ONE_CHILD));
    assert_eq!(RecordNames::lock_for(1), None);
    assert_eq!(RecordNames::lock_for(2), Some(ONE_CHILD));
}

// Mutant: `refresh` takes the rows of every answer (`wait => set_wait` replaced by `set_entries`).
#[test]
fn while_the_source_is_read_or_failed_the_names_and_the_choice_stay() {
    let scope = MemoryScope::default();
    let page: Arc<dyn PageScope> = Arc::new(scope.clone());
    let names = RecordNames::new(&input(&["a", "b"]), &ctx(), &page);
    names.choose(Some("b"));
    for load in [Load::Loading, Load::Failed("down".to_owned())] {
        let mut waiting = input(&[]);
        waiting.load = load.clone();
        names.refresh(&waiting);
        let keys: Vec<_> = names.names().into_iter().map(|x| x.key).collect();
        assert_eq!(keys, ["a", "b"], "{load:?}");
        assert_eq!(names.chosen().as_deref(), Some("b"), "{load:?}");
        assert_eq!(scope.chosen(SCOPE).as_deref(), Some("b"), "{load:?}");
    }
}

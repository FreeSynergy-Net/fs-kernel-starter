//! The contract of the Decorator: what `HeldRecords` says is what the wrapped `FormRecords` says, for EVERY method of the port with a
//! default in the trait (the defaults are "locked"/"none"/"unsupported": a method the wrapper does not pass on is a silent lock).
//! Over `--sample-data` records (no window, no service process); the sample set is the board of `tests/data/board-sample.toml`.
//!
//! Pattern: none - tests of the Decorator `HeldRecords`.

use super::*;
use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Limits as LayoutLimits, OpenCatalog};
use fs_forms_run::Described;

use crate::registry::SystemPackaged;
use crate::sources::{Modules, StarterSources};

const BOARD: &str = include_str!("../../../tests/data/board-sample.toml");
const FORM: &str = "cards-in-columns";
/// The sample module names its commands as the channels (`create`, `move`, `remove`); a real module says `task.create`, `card.move`.
const CREATE: &str = "create";

/// Sample records held by this process, with the page allowed to create (`may`) and the command in the command set.
fn held() -> Arc<HeldRecords> {
    let layout = read_layout(
        &mut BOARD.as_bytes(),
        std::path::Path::new("board.toml"),
        Format::Toml,
    )
    .expect("reads")
    .check(&OpenCatalog, &LayoutLimits::declared())
    .expect("checks");
    let sources = StarterSources::new(
        Modules::load(
            std::path::Path::new("/nonexistent/bundled"),
            std::path::Path::new("/nonexistent/system"),
            &SystemPackaged::new(),
        ),
        Limits::default(),
    );
    let held = crate::sources::sample::connect(&sources, Described::of(Some(&layout)))
        .expect("sample records");
    let mut forms = (*held.records.forms()).clone();
    for f in &mut forms {
        f.may = vec![CREATE.to_owned()];
        for r in &mut f.rows {
            r.may = vec!["move".to_owned()];
        }
        if !f.commands.iter().any(|c| c == CREATE) {
            f.commands.push(CREATE.to_owned());
        }
    }
    *held
        .records
        .fresh
        .write()
        .unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(forms));
    held
}

fn row_of(r: &HeldRecords) -> Option<String> {
    r.forms()
        .iter()
        .find(|f| f.declared.form.name == FORM)
        .and_then(|f| f.rows.first().map(|row| row.key.clone()))
}

/// Every method of the port with a default: the decorator answers as the wrapped records do (the same call, the same answer).
#[test]
fn every_method_with_a_default_says_what_the_wrapped_records_say() {
    let h = held();
    let w = &h.records;
    let row = row_of(&h);
    let rec = row.as_deref();
    assert_eq!(h.is_sample(), w.is_sample());
    assert_eq!(h.module_words().is_some(), w.module_words().is_some());
    assert_eq!(h.forms(), w.forms());
    assert_eq!(h.command_of(FORM, "move"), w.command_of(FORM, "move"));
    assert_eq!(h.channel_of(FORM, "move"), w.channel_of(FORM, "move"));
    assert_eq!(
        h.can_channel(FORM, "move", rec),
        w.can_channel(FORM, "move", rec)
    );
    assert_eq!(
        h.can_command(FORM, CREATE, None),
        w.can_command(FORM, CREATE, None)
    );
    assert_eq!(
        h.can_command(FORM, "remove", rec),
        w.can_command(FORM, "remove", rec)
    );
    assert_eq!(h.naming_field(FORM), w.naming_field(FORM));
    assert_eq!(h.stale(), w.stale());
    assert_eq!(h.source_problems(), w.source_problems());
    assert_eq!(h.unavailable(), w.unavailable());
    assert_eq!(h.reread(), w.reread());
    assert!(
        h.clock().now() <= w.clock().now(),
        "the system clock of the sample"
    );
    // the calls answer the same on a locked and on a given gesture
    assert_eq!(
        h.invoke_command(FORM, "task.nothing", None, &[]),
        w.invoke_command(FORM, "task.nothing", None, &[])
    );
    // the three the session owns (history, step back, counter) are the session's, not the wrapped records'
    assert_eq!(h.changed(), h.session().map_or(0, |s| s.counter()));
}

#[test]
fn the_page_may_create_so_the_command_without_a_record_is_allowed() {
    let h = held();
    assert!(h.can_command(FORM, CREATE, None), "page.may = [create]");
    assert!(!h.can_command(FORM, "remove", None));
}

#[test]
fn a_command_of_the_module_has_its_channel() {
    let h = held();
    assert_eq!(h.channel_of(FORM, "move").as_deref(), Some("move"));
}

#[test]
fn a_command_is_carried_out_and_not_called_unsupported() {
    let h = held();
    let row = row_of(&h).expect("a card");
    let column = h.forms()[0].rows[0]
        .get("column")
        .expect("a column")
        .to_owned();
    let answer = h.invoke_command(FORM, "move", Some(&row), &[("column".to_owned(), column)]);
    assert_ne!(
        answer,
        Answer::Refused(Reason::new("unsupported", "")),
        "{answer:?}"
    );
    assert_eq!(answer, Answer::Accepted);
}

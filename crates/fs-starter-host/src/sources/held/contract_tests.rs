//! The contract of the Decorator: what `HeldRecords` says is what the wrapped `FormRecords` says, for EVERY method of the port with a
//! default in the trait (the defaults are "locked"/"none"/"unsupported": a method the wrapper does not pass on is a silent lock).
//! Over `--sample-data` records (no window, no service process); the sample set is the board of `tests/data/board-sample.toml`.
//!
//! Pattern: none - tests of the Decorator `HeldRecords`.

use super::*;
use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Limits as LayoutLimits, OpenCatalog};
use fs_forms_run::{
    Described, FormAt, FormRow, Invocation, ModuleWords, NoRecords, SourceId, Writer,
};
use std::sync::{Mutex, PoisonError};

use crate::registry::SystemPackaged;
use crate::sources::{Modules, StarterSources};

const BOARD: &str = include_str!("../../../tests/data/board-sample.toml");
const FORM: &str = "cards-in-columns";
/// The sample module names its commands as the channels (`create`, `move`, `remove`); a real module says `task.create`, `card.move`.
const CREATE: &str = "create";
/// The form of the one source of the sample board.
const AT: FormAt<'_> = FormAt::new(SourceId::from_layout(1), FORM);
const SOURCE: SourceId = SourceId::from_layout(1);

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
    let held = crate::sources::sample::connect(&sources, Described::of(Some(&layout)), &[])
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
    let mut h = held();
    // values that differ from the defaults, so a method that is not passed on shows (a default says nothing)
    {
        let inner = Arc::get_mut(&mut h)
            .expect("one owner")
            .records
            .records_mut();
        *inner.stale.write().unwrap_or_else(PoisonError::into_inner) =
            Some("host-notice-data-reload".to_owned());
        let moment = inner.clock().now();
        inner.clock = Some(Arc::new(fs_forms_run::FixedClock::new(moment)));
        inner
            .problems
            .push((3, Coded::new("host-notice-data-unreachable")));
        // a command with a declaration (not the default `None`): the decorator must pass the declaration on, not answer the locked default
        let mut create = fs_forms_run::declared(CREATE, vec![fs_forms_run::param("title", true)]);
        create.revert = Some("task.restore".to_owned());
        inner.declared.push(create);
    }
    let w = &h.records;
    let row = row_of(&h);
    let rec = row.as_deref();
    assert_eq!(h.is_sample(), w.is_sample());
    assert_eq!(h.module_words().is_some(), w.module_words().is_some());
    assert_eq!(h.forms(), w.forms());
    assert_eq!(h.command_of(AT, "move"), w.command_of(AT, "move"));
    assert_eq!(h.channel_of(AT, "move"), w.channel_of(AT, "move"));
    assert_eq!(
        h.can_channel(AT, "move", rec),
        w.can_channel(AT, "move", rec)
    );
    assert_eq!(
        h.can_command(AT, CREATE, None),
        w.can_command(AT, CREATE, None)
    );
    assert_eq!(
        h.can_command(AT, "remove", rec),
        w.can_command(AT, "remove", rec)
    );
    assert_eq!(h.naming_field(AT), w.naming_field(AT));
    // the declaration of a command (FormRecords::declared, read through Records::command_decl): the same, and not the locked default
    assert!(
        w.command_decl(SOURCE, CREATE).is_some(),
        "the test declares one"
    );
    assert_eq!(
        h.command_decl(SOURCE, CREATE).map(|c| (c.key, c.revert)),
        w.command_decl(SOURCE, CREATE).map(|c| (c.key, c.revert))
    );
    assert_eq!(h.command_params(SOURCE, CREATE).len(), 1);
    assert!(h.can_revert(SOURCE, CREATE));
    assert_eq!(h.can_revert(SOURCE, CREATE), w.can_revert(SOURCE, CREATE));
    // the value of a field of a REAL row (the key of the first row, the field `title` the form maps): not empty, and the same through the
    // decorator; a decorator that does not pass `prefill` on answers the empty default and is red here
    let key = rec.expect("the sample has a row");
    assert!(
        !w.prefill(AT, key, "title").is_empty(),
        "the sample row has a title to put into the dialog"
    );
    assert_eq!(h.prefill(AT, key, "title"), w.prefill(AT, key, "title"));
    assert_eq!(h.stale().as_deref(), Some("host-notice-data-reload"));
    assert_eq!(h.stale(), w.stale());
    assert_eq!(h.source_problems().len(), 1);
    assert_eq!(h.source_problems(), w.source_problems());
    assert_eq!(h.unavailable(), w.unavailable());
    assert_eq!(h.reread(), w.reread());
    assert_eq!(h.clock().now(), w.clock().now(), "the clock of the sample");
    // a gesture on a channel the module does not bind: the same refusal
    assert_eq!(
        h.invoke(AT, "nothing", None, &[]),
        w.invoke(AT, "nothing", None, &[])
    );
    assert_ne!(
        h.invoke(AT, "nothing", None, &[]),
        Answer::Accepted,
        "refused, as the wrapped records"
    );
    // the calls answer the same on a locked and on a given gesture
    assert_eq!(
        h.invoke_command(AT, "task.nothing", None, &[]),
        w.invoke_command(AT, "task.nothing", None, &[])
    );
    // the three the session owns (history, step back, counter) are the session's, not the wrapped records'
    assert_eq!(h.changed(), h.session().map_or(0, |s| s.counter()));
}

#[test]
fn the_page_may_create_so_the_command_without_a_record_is_allowed() {
    let h = held();
    assert!(h.can_command(AT, CREATE, None), "page.may = [create]");
    assert!(!h.can_command(AT, "remove", None));
}

#[test]
fn a_command_of_the_module_has_its_channel() {
    let h = held();
    assert_eq!(h.channel_of(AT, "move").as_deref(), Some("move"));
}

#[test]
fn a_command_is_carried_out_and_not_called_unsupported() {
    let h = held();
    let row = row_of(&h).expect("a card");
    let column = h.forms()[0].rows[0]
        .get("column")
        .expect("a column")
        .to_owned();
    let answer = h.invoke_command(AT, "move", Some(&row), &[("column".to_owned(), column)]);
    assert_ne!(
        answer,
        Answer::Refused(Reason::new("unsupported", "")),
        "{answer:?}"
    );
    assert_eq!(answer, Answer::Accepted);
}

/// The drop way (`invoke`, the channel itself) goes to the module too, and the board is read again after it.
#[test]
fn a_gesture_on_a_channel_is_carried_out() {
    let h = held();
    let row = row_of(&h).expect("a card");
    let column = h.forms()[0].rows[0]
        .get("column")
        .expect("a column")
        .to_owned();
    let answer = h.invoke(AT, "move", Some(&row), &[("column".to_owned(), column)]);
    assert_eq!(answer, Answer::Accepted, "{answer:?}");
}

/// `reread` reads through the writer (the default of `FormRecords` reads nothing) and says nothing stale afterwards.
#[test]
fn reread_reads_the_module_again() {
    let h = held();
    *h.records
        .stale
        .write()
        .unwrap_or_else(PoisonError::into_inner) = Some("host-notice-data-reload".to_owned());
    assert_eq!(h.reread(), Ok(()));
    assert_eq!(h.stale(), None);
}

/// A connection that answers what no default of the port answers, and notes every call it gets.
#[derive(Debug)]
struct Probe {
    forms: Vec<FormData>,
    calls: Mutex<Vec<Invocation>>,
}

impl Writer for Probe {
    fn invoke(&self, call: &Invocation) -> Result<(), Coded> {
        self.calls.lock().expect("calls").push(call.clone());
        Ok(())
    }
    fn reload(&self) -> Result<Vec<FormData>, Coded> {
        Ok(self.forms.clone())
    }
    fn page(&self, _: &str, scope: &str) -> Result<Option<Vec<FormRow>>, Coded> {
        Ok(Some(vec![FormRow::from_values(
            scope,
            Vec::<String>::new(),
            &[],
            Vec::<(String, String)>::new(),
        )]))
    }
}

#[derive(Debug)]
struct SomeWords;

impl ModuleWords for SomeWords {
    fn in_locale(&self, _: &fs_components_words::Locale) -> Arc<dyn fs_components_words::Words> {
        unreachable!("only the presence is asked")
    }
}

/// EVERY method of the port whose wrapped answer can differ from the default of the trait: first the wrapped answer is checked against
/// `NoRecords` (the defaults), so the comparison means something, then the holder must say the same. A method the holder does not
/// pass on answers the default and is red here. Not here: `side` (no default), `unavailable` (the wrapped records never say it),
/// `history`, `step_back`, `changed` (the session answers them, `tests/sample_data.rs`).
#[test]
fn no_method_of_the_port_falls_back_to_its_default() {
    let mut h = held();
    let probe = Arc::new(Probe {
        forms: (*h.records.forms()).clone(),
        calls: Mutex::new(Vec::new()),
    });
    {
        let held = Arc::get_mut(&mut h).expect("one owner");
        let inner = held.records.records_mut();
        inner.writer = Some(Arc::clone(&probe) as Arc<dyn Writer>);
        inner.module_words = Some(Arc::new(SomeWords));
        let moment = inner.clock().now();
        inner.clock = Some(Arc::new(fs_forms_run::FixedClock::new(moment)));
        inner
            .problems
            .push((3, Coded::new("host-notice-data-unreachable")));
        *inner.stale.write().unwrap_or_else(PoisonError::into_inner) =
            Some("host-notice-data-reload".to_owned());
        let mut create = fs_forms_run::declared(CREATE, vec![fs_forms_run::param("title", true)]);
        create.revert = Some("task.restore".to_owned());
        inner.declared.push(create);
    }
    let (w, d) = (&h.records, NoRecords);
    let key = row_of(&h).expect("the sample has a row");
    let rec = Some(key.as_str());

    macro_rules! passed_on {
        ($($m:ident($($a:expr),*)),* $(,)?) => {$(
            assert_ne!(w.$m($($a),*), d.$m($($a),*), "the probe says nothing for {}", stringify!($m));
            assert_eq!(h.$m($($a),*), w.$m($($a),*), "{} is not passed on", stringify!($m));
        )*};
    }
    passed_on!(
        is_sample(),
        forms(),
        command_of(AT, "move"),
        channel_of(AT, "move"),
        can_channel(AT, "move", rec),
        can_command(AT, CREATE, None),
        can_revert(SOURCE, CREATE),
        prefill(AT, &key, "title"),
        naming_field(AT),
        page(AT, "lanes"),
        source_problems(),
    );
    assert!(d.command_decl(SOURCE, CREATE).is_none());
    assert!(h.command_decl(SOURCE, CREATE).is_some(), "command_decl");
    assert_eq!(d.command_params(SOURCE, CREATE).len(), 0);
    assert_eq!(h.command_params(SOURCE, CREATE).len(), 1, "command_params");
    assert!(d.module_words().is_none());
    assert!(h.module_words().is_some(), "module_words");
    assert_eq!(h.clock().now(), w.clock().now(), "clock");
    assert_eq!(h.stale().as_deref(), Some("host-notice-data-reload"));

    // the two gestures reach the connection, with the source they were asked for
    let column = [("column".to_owned(), "c".to_owned())];
    assert_eq!(h.invoke(AT, "move", rec, &column), Answer::Accepted);
    assert_eq!(
        h.invoke_command(AT, CREATE, None, &column),
        Answer::Accepted
    );
    let calls = probe.calls.lock().expect("calls");
    assert_eq!(calls.len(), 2, "invoke and invoke_command");
    assert!(calls.iter().all(|c| c.source == SOURCE), "{calls:?}");
    drop(calls);

    // a choice of the page: a source follows it, the records read again and say so
    let follows = Want {
        n: 1,
        range: "planning@>=0.0.1, <0.1.0".into(),
        data_type: "Task".into(),
        scope: String::new(),
        forms: Vec::new(),
        follows: Some("boards".into()),
        template: None,
    };
    let h = Arc::into_inner(h)
        .expect("one owner")
        .following(vec![follows], Wires::default());
    assert!(!d.rescope("boards", Some("b1")));
    assert!(h.rescope("boards", Some("b1")), "rescope");
}

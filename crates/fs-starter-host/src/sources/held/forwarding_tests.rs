//! No method of the port `Records` falls back to its default in `HeldRecords`: the wrapped records are made to answer something the
//! default never says, and the holder must say the same.
//!
//! Pattern: Test Double (a `Writer` and `ModuleWords` that answer and note) against the Decorator `HeldRecords`.

use std::sync::{Mutex, PoisonError};

use fs_forms_run::{FormRow, Invocation, ModuleWords, NoRecords, Writer};

use super::contract_tests::{AT, CREATE, SOURCE, held, row_of};
use super::*;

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
        inner.clock = Some(Arc::new(fs_kernel_types::FixedClock::at(moment)));
        inner
            .problems
            .push((3, Coded::new("host-notice-data-unreachable")));
        *inner.stale.write().unwrap_or_else(PoisonError::into_inner) =
            Some("host-notice-data-reload".to_owned());
        let mut create = fs_forms_run::declared(CREATE, vec![fs_forms_run::param("title", true)]);
        create.revert = Some(
            <fs_kernel_interfaces::object::CommandKey as fs_kernel_types::CheckedName>::parse(
                "task.restore",
            )
            .expect("a command key"),
        );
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
        channel_of(AT, "task.move"),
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
    assert_eq!(h.invoke(AT, "move", rec, &column), accepted());
    assert_eq!(h.invoke_command(AT, CREATE, None, &column), accepted());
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

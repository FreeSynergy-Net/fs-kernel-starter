//! A double click that enters a record (`activate`/`open` of a row whose read command answers a scope) reaches the port
//! `Writer::open_scope`: the source is read in that scope from then on; a refused scope leaves it as it was.
//!
//! Pattern: Adapter test (port `Sources` -> `dyn Records`) against the fake module as a service process.

mod support;
use std::path::Path;

use fs_forms_run::{FormAt, Ruling, SourceId, Sources, Want};
use fs_kernel_types::contract_name::CheckedName;
use support::inproc::{reads_in, setup};
use support::install::{GOOD_FORMS, commands};

#[test]
fn an_entered_scope_is_read_and_a_refused_one_changes_nothing() {
    let s = setup("groups", GOOD_FORMS, &commands("groups", "0.1.0"), 300);
    let want = Want {
        n: 1,
        range: "groups@>=0.1.0, <0.2.0".into(),
        data_type: "Group".into(),
        scope: String::new(),
        forms: Vec::new(),
        follows: None,
        template: None,
    };
    let records = s
        .sources
        .connect_wanted(&[want], None, Path::new("x"))
        .expect("connected");
    let at = FormAt::new(SourceId::from_layout(1), "tree");

    let entered = records.open_scope(at, "folder?id=a");
    assert!(matches!(entered, Ruling::Yes(_)), "{entered:?}");
    // read once on trial and once again as the records of the window
    assert_eq!(reads_in("folder?id=a"), 2);

    // the fake refuses the scope `gone` as a module does for a record that is not there
    let refused = records.open_scope(at, "gone");
    let Ruling::No(refusal) = refused else {
        panic!("{refused:?}");
    };
    assert_eq!(refusal.code().as_str(), "form-source-unknown-scope");
    assert!(records.forms().iter().any(|f| !f.rows.is_empty()));

    // a source the window does not read is refused without asking the module
    let other = records.open_scope(FormAt::new(SourceId::from_layout(7), "tree"), "folder?id=b");
    assert!(matches!(other, Ruling::No(_)), "{other:?}");
    assert_eq!(reads_in("folder?id=b"), 0);
}

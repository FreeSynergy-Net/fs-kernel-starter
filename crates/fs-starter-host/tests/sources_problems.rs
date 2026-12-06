//! The problem of a source from number 2 reaches the records the WINDOW gets: `connect_wanted` of the port `Sources` (the same road the
//! window takes) hands out `HeldRecords`, and its `source_problems()` must say `(2, code)` while the forms of source 1 are there.
//! The service is the fake module (a real process started by the host through the registry, level 2). The refusal of an unknown scope by
//! the REAL planning service is tested at `read_pages` (`module_planning.rs`): the fake accepts any scope, and planning cannot be started
//! from here as a process (no binary of it in this workspace).
//!
//! Pattern: Adapter test (port `Sources` -> `dyn Records`); every system (the pipe of a module on Windows).

mod support;
use std::path::Path;

use fs_forms_run::{Sources, Want};
use support::inproc::{reads_in, setup};
use support::install::{GOOD_FORMS, commands};

fn want(n: u32, t: &str, scope: &str) -> Want {
    Want {
        n,
        range: "groups@>=0.1.0, <0.2.0".into(),
        data_type: t.into(),
        scope: scope.into(),
        forms: Vec::new(),
        follows: None,
        template: None,
    }
}

#[test]
fn an_unserved_second_source_reaches_the_window_records_as_a_problem_and_source_one_is_read() {
    let s = setup("groups", GOOD_FORMS, &commands("groups", "0.1.0"), 300);
    let records = s
        .sources
        .connect_wanted(
            &[want(1, "Group", ""), want(2, "Ghost", "")],
            None,
            Path::new("x"),
        )
        .unwrap();
    // the forms of source 1 are there and the problem of source 2 is on the records the WINDOW holds (`HeldRecords::source_problems`)
    assert!(
        records
            .forms()
            .iter()
            .any(|f| f.source == 1 && !f.rows.is_empty()),
        "the rows of source 1"
    );
    let problems = records.source_problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(
        (problems[0].0, problems[0].1.code.as_str()),
        (2, "host-notice-source-type-unserved")
    );
}

#[test]
fn want_forms_reach_the_selection_through_connect_wanted() {
    // the fake module declares forms of type Group; a Want that names a form no entry has reads none of them
    let s = setup("groups", GOOD_FORMS, &commands("groups", "0.1.0"), 300);
    let mut w = want(1, "Group", "");
    let all = s
        .sources
        .connect_wanted(&[w.clone()], None, Path::new("x"))
        .unwrap()
        .forms()
        .len();
    assert!(all > 0, "without names the forms of the type are read");
    w.forms = vec!["no-such-form".into()];
    let none = s
        .sources
        .connect_wanted(&[w], None, Path::new("x"))
        .unwrap()
        .forms()
        .len();
    assert_eq!(none, 0, "named forms limit the read");
}

/// A source that follows a choice (`selected-list`) through a scope template reads NOTHING while nothing is chosen (its scope `""` would
/// be "all", the tasks of every board); the same source without a template reads (a plain `selected-list` means "all" until chosen).
#[test]
fn a_template_source_with_nothing_chosen_is_not_read_through_connect_wanted() {
    let s = setup("groups", GOOD_FORMS, &commands("groups", "0.1.0"), 300);
    let mut w = want(1, "Group", "");
    w.follows = Some("boards".into());
    let plain = s
        .sources
        .connect_wanted(&[w.clone()], None, Path::new("x"))
        .unwrap();
    assert!(!plain.forms().is_empty(), "no template: read as all");
    w.template = Some("groups:{selected-list}".into());
    let templated = s
        .sources
        .connect_wanted(&[w.clone()], None, Path::new("x"))
        .unwrap();
    assert_eq!(
        templated.forms().len(),
        0,
        "template, nothing chosen: not read"
    );
    // a slip (unknown word) never follows and never reads
    w.follows = None;
    w.template = Some("groups:{nope}".into());
    let slip = s
        .sources
        .connect_wanted(&[w], None, Path::new("x"))
        .unwrap();
    assert_eq!(slip.forms().len(), 0, "a slip is not read");
}

/// The road a window takes: `connect_wanted` marks the source that follows a choice, a delete of the chosen record (the module refuses the
/// scope `gone`) is a problem of THAT source and not a failure of the whole read, the source rests, and the next choice reads it again.
#[test]
fn a_following_source_whose_chosen_record_is_gone_rests_and_the_next_choice_reads_it_again() {
    use fs_forms_run::Records;
    use std::sync::Arc;
    let s = setup("groups", GOOD_FORMS, &commands("groups", "0.1.0"), 300);
    let mut w = want(1, "Group", "");
    w.follows = Some("boards".into());
    let records = s
        .sources
        .connect_wanted(&[w], None, Path::new("x"))
        .unwrap();
    let read = |r: &Arc<dyn Records>| {
        r.forms()
            .iter()
            .any(|f| f.source == 1 && !f.rows.is_empty())
    };
    assert!(read(&records), "nothing chosen: read as all");
    // the chosen record is gone: the read again succeeds (a problem of the source, not an error), the source reads nothing
    assert!(records.rescope("boards", Some("gone")), "read again");
    assert_eq!(records.stale(), None, "no failed reload");
    assert!(!read(&records), "the source rests while its choice is gone");
    // the source rests: a second read again (`reread` = `ModuleWriter::reload`) does NOT ask the module for the gone record again
    let asked = reads_in("gone");
    assert!(asked >= 1, "the gone record was asked once");
    records.reread().unwrap();
    assert_eq!(reads_in("gone"), asked, "the resting source is not read");
    assert_eq!(reads_in("home"), 0);
    // the window took the choice back: the next choice reads it again
    assert!(records.rescope("boards", Some("home")), "read again");
    assert!(read(&records), "read again in the new scope");
    assert!(reads_in("home") >= 1, "read in the scope of the new choice");
}

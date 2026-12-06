//! A choice of the page tells the records (`Records::rescope`): the sources that follow it are read again in the chosen scope, none other,
//! and the holder (`delegate_gestures!`) passes the call and the answer on.
//!
//! Pattern: Test Double (a `Writer` that says in which scopes it was asked to read).

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use fs_forms_bind::{FormRef, ModuleForm};
use fs_forms_run::{Coded, FormData, FormRecords, Invocation, Records, SideItem, Want, Writer};

use super::super::entries::Wire;
use super::super::lines::SourceRead;
use super::{Followed, Wires, idle_at_start};

const BOARD: &str = "urn:uuid:11111111-2222-3333-4444-555555555555";

/// Reads through the shared wires and notes the scopes of every read; `fail` makes the read fail.
#[derive(Debug)]
struct Reads {
    wires: Wires,
    seen: Mutex<Vec<Vec<String>>>,
    fail: bool,
}

impl Writer for Reads {
    fn invoke(&self, _: &Invocation) -> Result<(), Coded> {
        Ok(())
    }
    fn reload(&self) -> Result<Vec<FormData>, Coded> {
        self.seen
            .lock()
            .unwrap()
            .push(self.wires.snapshot().into_iter().map(|w| w.scope).collect());
        if self.fail {
            Err(Coded::new("host-notice-data-unreachable"))
        } else {
            Ok(Vec::new())
        }
    }
}

fn wire(source: u32) -> Wire {
    Wire {
        source,
        form: ModuleForm {
            data_type: "Task".into(),
            form: FormRef {
                name: "rows".into(),
                major: 1,
                minor: 0,
            },
            map: Vec::new(),
            fields: Vec::new(),
        },
        data_type: "Task".into(),
        scope: String::new(),
        follows: false,
    }
}

fn want(n: u32, follows: Option<&str>, template: Option<&str>) -> Want {
    Want {
        n,
        range: "planning@>=0.1.0, <0.2.0".into(),
        data_type: "Task".into(),
        scope: String::new(),
        forms: Vec::new(),
        follows: follows.map(str::to_owned),
        template: template.map(str::to_owned),
    }
}

/// Source 1 follows the choice in `boards` (`template`: with the scope template `lanes:column:{selected-list}`), source 2 reads everything.
fn with_template(fail: bool, template: Option<&str>) -> (Followed, Arc<Reads>) {
    let first = want(1, Some("boards"), template);
    let idle = idle_at_start(std::slice::from_ref(&first));
    let wires = Wires::new(vec![wire(1), wire(2)], idle);
    let reads = Arc::new(Reads {
        wires: wires.clone(),
        seen: Mutex::new(Vec::new()),
        fail,
    });
    let held = FormRecords {
        writer: Some(Arc::clone(&reads) as Arc<dyn Writer>),
        ..FormRecords::default()
    };
    let followed = Followed::new(held).following(vec![first], wires);
    (followed, reads)
}

fn records(fail: bool) -> (Followed, Arc<Reads>) {
    with_template(fail, None)
}

fn seen(r: &Reads) -> Vec<Vec<String>> {
    r.seen.lock().unwrap().clone()
}

#[test]
fn a_choice_reads_the_following_source_again_in_the_chosen_scope() {
    let (f, reads) = records(false);
    assert!(f.rescope("boards", Some(BOARD)));
    assert_eq!(seen(&reads), [[BOARD.to_owned(), String::new()]]);
}

#[test]
fn a_cleared_choice_reads_again_in_no_scope() {
    let (f, reads) = records(false);
    assert!(f.rescope("boards", Some(BOARD)));
    assert!(f.rescope("boards", None));
    assert_eq!(seen(&reads)[1], [String::new(), String::new()]);
}

#[test]
fn a_choice_no_source_follows_reads_nothing() {
    let (f, reads) = records(false);
    assert!(!f.rescope("labels", Some(BOARD)));
    assert_eq!(seen(&reads), Vec::<Vec<String>>::new());
    // records that follow nothing (a window without `selected-list`) answer the same
    let none = Followed::new(FormRecords::default());
    assert!(!none.rescope("boards", Some(BOARD)));
}

#[test]
fn a_failed_read_says_false_and_keeps_the_notice() {
    let (f, reads) = records(true);
    assert!(!f.rescope("boards", Some(BOARD)));
    assert_eq!(seen(&reads).len(), 1, "it was tried");
    assert_eq!(f.stale().as_deref(), Some("host-notice-data-reload"));
}

/// The holder of the starter: everything of the gesture side goes to `records`, so does `rescope` (the answer comes back).
struct Holder {
    records: Followed,
}

impl Records for Holder {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fs_forms_run::delegate_gestures!(me => me.records);
}

#[test]
fn the_macro_of_the_holder_reaches_the_rescope_of_the_records() {
    let (records, reads) = records(false);
    let holder = Holder { records };
    assert!(holder.rescope("boards", Some(BOARD)));
    assert_eq!(seen(&reads).len(), 1);
}

const TEMPLATE: &str = "lanes:column:{selected-list}";

#[test]
fn a_template_source_reads_the_scope_the_choice_makes_of_it() {
    let (f, reads) = with_template(false, Some(TEMPLATE));
    assert!(f.rescope("boards", Some(BOARD)));
    assert_eq!(
        seen(&reads),
        [[format!("lanes:column:{BOARD}"), String::new()]]
    );
}

#[test]
fn a_template_source_with_nothing_chosen_is_not_read_at_all() {
    let (f, reads) = with_template(false, Some(TEMPLATE));
    // the start: nothing chosen, source 1 is not in the reads (its scope `""` would be "all", the tasks of every board)
    assert_eq!(f.wires.snapshot().len(), 1);
    assert!(f.rescope("boards", Some(BOARD)));
    assert!(f.rescope("boards", None));
    // after the cleared choice only source 2 is read, never source 1 with `""`
    assert_eq!(seen(&reads)[1], [String::new()]);
    assert_eq!(f.wires.snapshot()[0].source, 2);
}

#[test]
fn the_start_leaves_idle_the_sources_that_read_nothing() {
    let plain = want(1, Some("boards"), None);
    let templated = want(2, Some("boards"), Some(TEMPLATE));
    let slip = want(3, None, Some("lanes:{nope}"));
    let fixed = want(4, None, None);
    let idle = idle_at_start(&[plain, templated, slip, fixed]);
    assert_eq!(idle, BTreeSet::from([2, 3]));
}

#[test]
fn a_choice_no_source_follows_reads_nothing_with_a_template_too() {
    let (f, reads) = with_template(false, Some(TEMPLATE));
    assert!(!f.rescope("labels", Some(BOARD)));
    assert_eq!(seen(&reads), Vec::<Vec<String>>::new());
}

fn refused(code: &str) -> Coded {
    Coded::new(code)
}

#[test]
fn only_a_gone_choice_is_a_problem_of_a_first_source_that_follows_and_every_other_refusal_stays_an_error()
 {
    let mut follower = wire(1);
    follower.follows = true;
    let plain = wire(1);
    let second = wire(2);
    let gone = refused("form-source-unknown-scope");
    let other = refused("form-source-unknown-form");
    assert!(
        follower.tolerates(&gone),
        "the chosen record is gone: a problem of the source"
    );
    assert!(
        !follower.tolerates(&other),
        "another refusal of a follower is not swallowed"
    );
    assert!(
        !plain.tolerates(&gone),
        "a first source without a choice stays an error"
    );
    assert!(second.tolerates(&other), "sources from 2 on as before");
}

#[test]
fn a_follower_refused_for_its_gone_choice_rests_until_the_next_choice_and_others_are_read() {
    let mut first = wire(1);
    first.follows = true;
    let wires = Wires::new(vec![first, wire(2)], BTreeSet::new());
    wires.rest_gone(&[(2, refused("form-source-unknown-scope"))]);
    assert_eq!(
        wires.snapshot().len(),
        2,
        "source 2 follows nothing: it keeps reading"
    );
    wires.rest_gone(&[(1, refused("form-source-unknown-form"))]);
    assert_eq!(
        wires.snapshot().len(),
        2,
        "another refusal does not put it to rest"
    );
    wires.rest_gone(&[(1, refused("form-source-unknown-scope"))]);
    let reading: Vec<u32> = wires.snapshot().iter().map(|w| w.source).collect();
    assert_eq!(reading, [2]);
}

#[test]
fn only_the_sources_that_follow_a_choice_are_marked_as_followers() {
    let wires = Wires::new(vec![wire(1), wire(2)], BTreeSet::new())
        .following(&[want(1, Some("boards"), None), want(2, None, None)]);
    let marked: Vec<(u32, bool)> = wires
        .snapshot()
        .iter()
        .map(|w| (w.source, w.follows))
        .collect();
    assert_eq!(marked, [(1, true), (2, false)]);
}

#[test]
fn the_line_of_a_template_source_names_the_source_and_the_filled_scope() {
    let (f, reads) = with_template(false, Some(TEMPLATE));
    assert!(f.rescope("boards", Some(BOARD)));
    let wires = reads.wires.snapshot();
    let w = wires.iter().find(|w| w.source == 1).unwrap();
    let line = SourceRead {
        form: &w.form.form.name,
        source: w.source,
        scope: &w.scope,
        records: 4,
    }
    .line();
    assert!(line.contains("source=1"), "{line}");
    assert!(
        line.contains(&format!("scope=lanes:column:{BOARD}")),
        "{line}"
    );
    assert!(line.ends_with("records=4"), "{line}");
}

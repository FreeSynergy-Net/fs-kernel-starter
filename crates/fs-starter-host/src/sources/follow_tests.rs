//! A choice of the page tells the records (`Records::rescope`): the sources that follow it are read again in the chosen scope, none other,
//! and the holder (`delegate_gestures!`) passes the call and the answer on.
//!
//! Pattern: Test Double (a `Writer` that says in which scopes it was asked to read).

use std::sync::{Arc, Mutex};

use fs_forms_bind::{FormRef, ModuleForm};
use fs_forms_run::{Coded, FormData, FormRecords, Invocation, Records, SideItem, Writer};

use super::super::entries::Wire;
use super::{Followed, Wires};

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
    }
}

/// Source 1 follows the choice in `boards`, source 2 reads everything.
fn records(fail: bool) -> (Followed, Arc<Reads>) {
    let wires = Wires::new(vec![wire(1), wire(2)]);
    let reads = Arc::new(Reads {
        wires: wires.clone(),
        seen: Mutex::new(Vec::new()),
        fail,
    });
    let held = FormRecords {
        writer: Some(Arc::clone(&reads) as Arc<dyn Writer>),
        ..FormRecords::default()
    };
    let followed = Followed::new(held).following(vec![(1, "boards".into())], wires);
    (followed, reads)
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

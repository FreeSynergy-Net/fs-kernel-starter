//! The carried revision end to end over the REAL person module (compiled in as the linked maker, its store, its compare-and-set): the
//! revision is read with the record (`RecordView.revision`, read by the starter into `FormData.revisions`), pinned when the dialog opens
//! (the forms host primitives `Pin` / `OpenDialogs` / `Expectation`, as the write gate of `fs-forms-run` uses them), sent back as
//! `Invocation.expect` (starter writer, wire `invokeIf`) and decided by the module alone.
//!
//! (a) open + save: the write is applied and the revision moves on. (b) a second writer saved first: the save is refused as
//! `form-source-conflict` (409, `Conflict.by.revision`), nothing is written, the host reads again and the dialog is spent.
//!
//! HONEST SCOPE: the write gate itself (`WriteGate`, crate-private in fs-forms-run) is not driven here; its steps are made by hand with
//! the public primitives. The gate is proven over a fake module by `write_gate/expect_tests.rs` of fs-forms-run v0.7.0. What is real
//! here: the starter reader and writer, the contract, the person service and its store.
//!
//! Pattern: Scenario test (given a stored profile, when a second writer moves it, then the stale save is a conflict).
#![cfg(all(feature = "linked", feature = "test-support", unix))]

use std::path::PathBuf;

use fs_forms_run::{
    DialogKey, Expectation, FormAt, Pin, Records, RequestAnswer, Ruling, SourceId, code_of_answer,
};
use fs_kernel_interfaces::object::LinkPlan;
use fs_starter::SystemPlaces;
use fs_starter_host::Registered;
use fs_starter_host::sources::entries::Wanted;
use fs_starter_host::sources::{Limits, LinkedModules, ModuleSource, StarterSources};

const FORM: &str = "rows";
const RANGE: &str = "person@>=0.0.5, <0.1.0";

/// A host whose only module is the real person service, linked in over its own temporary data folder.
fn host(data: &std::path::Path) -> StarterSources {
    let data = data.to_path_buf();
    let linked = LinkedModules::new("person", move |key| data.join(key), {
        let mut all = fs_kernel_interfaces::object::Registry::new();
        all.register(fs_person_service::maker()).unwrap();
        all
    })
    .unwrap();
    let places = SystemPlaces::for_test(
        vec![PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("no-system")],
        0,
    );
    let modules = linked.modules(&places);
    StarterSources::new(modules, Limits::default())
        .registered(
            &Registered::default()
                .linked(linked)
                .window_attested_as("tasks"),
        )
        .linked_by(LinkPlan::read("*=linked").unwrap())
}

fn want() -> Vec<Wanted> {
    vec![
        Wanted {
            n: 1,
            data_type: "Profile".into(),
            scope: String::new(),
            forms: vec!["rows".into()],
        },
        // the form that offers the owner's first act (`me.create`) is of type Person
        Wanted {
            n: 2,
            data_type: "Person".into(),
            scope: String::new(),
            forms: vec!["me".into()],
        },
    ]
}

fn at_me() -> FormAt<'static> {
    FormAt::new(SourceId::from_layout(2), "me")
}

fn at() -> FormAt<'static> {
    FormAt::new(SourceId::from_layout(1), FORM)
}

const UPDATE: &str = "person.update";

fn accepted(answer: &(RequestAnswer, Option<String>)) -> bool {
    matches!(answer.0, Ruling::Yes(_))
}

/// Every text of the rows of the `rows` form (source 1), in one line; the owner's own profile (made by `me.create`) is among them.
fn shown(records: &dyn Records) -> String {
    records
        .forms()
        .iter()
        .filter(|f| f.source == 1)
        .flat_map(|f| f.rows.iter())
        .flat_map(|row| row.values.iter())
        .flat_map(|(_, v)| v.iter().map(|t| t.text.clone()))
        .collect::<Vec<_>>()
        .join("|")
}

/// The key of the row of the profile made by name (`me.create` made another one, the owner's own).
fn id_of(records: &dyn Records, name: &str) -> String {
    records
        .forms()
        .iter()
        .filter(|f| f.source == 1)
        .flat_map(|f| f.rows.iter())
        .find(|row| {
            row.values
                .iter()
                .any(|(_, v)| v.iter().any(|t| t.text == name))
        })
        .unwrap_or_else(|| panic!("no row named {name}"))
        .key
        .clone()
}

/// What the write gate does at the opening of a dialog: the pin of the record is held by the dialog.
fn open(records: &dyn Records, id: &str) -> DialogKey {
    let decl = records.command_decl(SourceId::from_layout(1), UPDATE);
    assert!(
        Expectation::of(decl.as_ref()).is_required(),
        "person.update declares expect: required"
    );
    let key = DialogKey::new(FORM, UPDATE, id);
    let dialogs = records
        .dialogs(at())
        .expect("the records keep open dialogs");
    dialogs.open(&key, Pin::read(records, at(), id));
    key
}

/// What the write gate does at the save: the `expect` is the pin, the call is `invoke_command_expecting`; nothing is an argument.
fn save(
    records: &dyn Records,
    key: &DialogKey,
    id: &str,
    name: &str,
) -> (RequestAnswer, Option<String>) {
    let decl = records.command_decl(SourceId::from_layout(1), UPDATE);
    let pin = records.dialogs(at()).and_then(|d| d.pinned(key));
    let expect = Expectation::of(decl.as_ref())
        .expect_of(pin.as_ref())
        .expect("a pin");
    assert!(expect.is_some(), "the pin carries the revision");
    records.invoke_command_expecting(
        at(),
        UPDATE,
        Some(id),
        &[("name".into(), name.into())],
        expect.as_ref(),
    )
}

#[test]
fn the_carried_revision_is_saved_and_a_stale_save_is_a_conflict_over_the_real_person_module() {
    let dir = tempfile::Builder::new().prefix("e2e").tempdir().unwrap();
    let sources = host(dir.path());
    let first_held = sources
        .connect_for(RANGE, &want(), |_| {})
        .expect("connect");
    let first: &dyn Records = &first_held;
    // the first act on an owner-less store: `me.create` with a name (human only), then the first profile
    let me = first.invoke_command_made(
        at_me(),
        "me.create",
        None,
        &[("name".into(), "Owner".into())],
    );
    assert!(accepted(&me), "me.create: {me:?}");
    let made = first.invoke_command_made(
        at(),
        "person.profile.create",
        None,
        &[("name".into(), "Ada".into())],
    );
    assert!(accepted(&made), "create: {made:?}");
    let id = id_of(first, "Ada");
    let rev0 = first
        .revision(at(), &id)
        .expect("the record carries a revision (RecordView.revision)");

    // (a) open + save: applied, the revision moved on, no revision is a value of the row
    let key = open(first, &id);
    let done = save(first, &key, &id, "Ada Lovelace");
    assert!(accepted(&done), "(a) save: {done:?}");
    let rev1 = first
        .revision(at(), &id)
        .expect("a revision after the save");
    assert_ne!(rev1, rev0, "(a) the write moved the revision");
    assert!(
        shown(first).contains("Ada Lovelace"),
        "(a) {}",
        shown(first)
    );

    // (b) two dialogs open on the same revision; the second writer (its own connection) saves first
    let key = open(first, &id);
    let second_held = sources
        .connect_for(RANGE, &want(), |_| {})
        .expect("second connect");
    let second: &dyn Records = &second_held;
    assert_eq!(
        second.revision(at(), &id),
        Some(rev1.clone()),
        "both read the same revision"
    );
    let other = open(second, &id);
    let done = save(second, &other, &id, "Second writer");
    assert!(accepted(&done), "(b) the second writer: {done:?}");
    let rev2 = second.revision(at(), &id).unwrap();
    assert_ne!(rev2, rev1);
    // the first dialog still holds rev1: refused as a conflict, nothing written
    let stale = save(first, &key, &id, "Stale save");
    let Ruling::No(why) = &stale.0 else {
        panic!("(b) a stale save must be refused: {stale:?}")
    };
    assert_eq!(
        code_of_answer(&stale.0).as_deref(),
        Some("form-source-conflict"),
        "(b) {why:?}"
    );
    // the host read again: the new record and its revision, the spent dialog holds no pin, and the stale name was never applied
    assert_eq!(
        first.revision(at(), &id),
        Some(rev2),
        "(b) reloaded to the new revision"
    );
    assert_eq!(
        first.dialogs(at()).unwrap().pinned(&key),
        None,
        "(b) the dialog is reset"
    );
    let now = shown(first);
    assert!(
        now.contains("Second writer") && !now.contains("Stale save"),
        "(b) {now}"
    );
}

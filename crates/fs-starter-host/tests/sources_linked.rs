//! The way `linked` over made-up makers: the host knows exactly their modules, reads and writes them without a socket or a folder,
//! the module sees the person who runs the process under their system id, the version of a compiled catalog is compared as for a
//! folder, and a part the build cannot reach refuses the start before anything is made.
//!
//! Pattern: Contract test of the way `linked`; the test doubles are in `sources_linked/fake.rs`.
//!
//! A part without a maker being absent (the settings service) is a test of `sources/ways_tests.rs`.

#![cfg(all(feature = "linked", unix))]
#![allow(clippy::unused_async_trait_impl, clippy::unnecessary_literal_bound)] // the fake: nothing to await

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use fs_components_words::{Args, Locale, TextId};
use fs_forms_run::{Invocation, Records, RevisionToken, SourceId};
use fs_kernel_interfaces::object::LinkPlan;
use fs_kernel_interfaces::owner::fake::person;
use fs_starter::SystemPlaces;
use fs_starter_host::Registered;
use fs_starter_host::sources::{Limits, LinkedModules, ModuleSource, StarterSources};

#[path = "sources_linked/fake.rs"]
mod fake;
use fake::{CARD_REVISION, ME, Seen, makers};

/// The sources of a host built with these makers, opened by `plan`; no system place of this machine is read.
fn host(seen: &Arc<Seen>, plan: &str) -> StarterSources {
    let nowhere = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("no-system");
    let linked = LinkedModules::new("person", move |key| nowhere.join(key), makers(seen)).unwrap();
    let places = SystemPlaces::for_test(
        vec![PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("no-system")],
        0,
    );
    let modules = linked.modules(&places);
    StarterSources::new(modules, Limits::default())
        .registered(&Registered::default().linked(linked))
        .linked_by(LinkPlan::read(plan).unwrap())
}

fn me_of_the_system() -> String {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata("/proc/self").unwrap().uid().to_string()
}

#[test]
fn a_linked_module_is_read_and_written_as_the_person_who_runs_the_program() {
    let seen = Arc::new(Seen::default());
    let sources = host(&seen, "*=linked,process");
    let mut names: Vec<&str> = sources.modules().known().iter().map(|k| &*k.name).collect();
    names.sort_unstable();
    assert_eq!(names, ["cards", "person"]);
    assert_eq!(seen.made.load(Ordering::SeqCst), 0, "knowing makes nothing");
    let window = sources
        .connect_held("cards@>=0.1.0, <0.2.0", |_| {})
        .expect("read");
    assert_eq!(window.parts(), ["person", "cards"]);
    assert_eq!(seen.made.load(Ordering::SeqCst), 2);
    sources
        .invoke("cards", "cards.card.move", "c1", &[])
        .expect("written");
    let wrote = seen.wrote.lock().unwrap().clone();
    assert_eq!(wrote.len(), 1);
    let id = format!("system_id: \"{}\"", me_of_the_system());
    assert!(wrote[0].0.contains(&id), "{wrote:?}");
    assert_eq!(wrote[0].1, person(ME));
    assert!(wrote[0].0.ends_with("in_person=true"), "{wrote:?}");
    // a second window of the same program gets the same modules, none is made again
    sources
        .connect_held("cards@>=0.1.0, <0.2.0", |_| {})
        .expect("read again");
    assert_eq!(seen.made.load(Ordering::SeqCst), 2);
}

#[test]
fn the_version_of_a_compiled_catalog_is_compared_as_for_a_folder() {
    let seen = Arc::new(Seen::default());
    let no = host(&seen, "*=linked")
        .connect_held("cards@>=0.2.0, <0.3.0", |_| {})
        .err()
        .expect("too old");
    assert_eq!(no.code, "host-notice-data-contract");
    assert_eq!(seen.made.load(Ordering::SeqCst), 0);
}

/// Only a build without the way `process`: a package that names only `process` does not start.
#[cfg(not(feature = "process"))]
#[test]
fn a_linked_build_refuses_a_plan_of_processes_before_anything_is_made() {
    let seen = Arc::new(Seen::default());
    let no = host(&seen, "*=process")
        .connect_held("cards@>=0.1.0, <0.2.0", |_| {})
        .err()
        .expect("no way");
    assert!(
        fs_starter_host::sources::line(&no).contains("no-link-way"),
        "{no:?}"
    );
    assert_eq!(seen.made.load(Ordering::SeqCst), 0);
}

/// A module compiled in has no folder: the default plan (`process` for every part) refuses it with `no-service`, and a program that
/// somebody put into `./<module>/service` where the person stands is not started.
#[cfg(feature = "process")]
#[test]
fn the_default_plan_starts_nothing_for_a_compiled_module_from_the_current_folder() {
    use std::os::unix::fs::PermissionsExt;
    let here = tempfile::tempdir().unwrap();
    let mark = here.path().join("started");
    for module in ["cards", "person"] {
        std::fs::create_dir(here.path().join(module)).unwrap();
        let service = here.path().join(module).join("service");
        std::fs::write(&service, format!("#!/bin/sh\n: > {}\n", mark.display())).unwrap();
        std::fs::set_permissions(&service, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    // the other tests of this file use absolute paths only
    std::env::set_current_dir(here.path()).unwrap();
    let seen = Arc::new(Seen::default());
    let sources = host(&seen, "*=process");
    let no = sources
        .connect_held("cards@>=0.1.0, <0.2.0", |_| {})
        .err()
        .expect("refused");
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(
        !mark.exists(),
        "a program of the current folder was started"
    );
    let line = fs_starter_host::sources::line(&no);
    assert!(line.contains("no-service"), "{line}");
    for known in sources.modules().known() {
        assert_eq!(known.service(), Err("no-service"), "{}", known.name);
    }
    assert_eq!(seen.made.load(Ordering::SeqCst), 0);
}

#[test]
fn a_linked_module_says_the_words_of_its_compiled_catalog() {
    let seen = Arc::new(Seen::default());
    let window = host(&seen, "*=linked")
        .connect_held("cards@>=0.1.0, <0.2.0", |_| {})
        .expect("read");
    let words = window.module_words().expect("the module brings words");
    for (locale, text) in [("en", "Email addresses"), ("de", "E-Mail-Adressen")] {
        let said = words
            .in_locale(&Locale::parse(locale).unwrap())
            .say(&TextId::new("person.emails"), &Args::new());
        assert_eq!(said.text(), text);
    }
}

#[test]
fn the_revision_a_record_carries_is_read_and_goes_back_as_the_expect_of_the_write() {
    let seen = Arc::new(Seen::default());
    let sources = host(&seen, "*=linked,process");
    let window = sources
        .connect_held("cards@>=0.1.0, <0.2.0", |_| {})
        .expect("read");
    // the rows of the read carry the revision of the record, as the opaque token the module served
    let token = RevisionToken::from_wire_text(CARD_REVISION).expect("a wire token");
    let forms = window.forms();
    assert_eq!(forms[0].revisions, vec![("c1".to_owned(), token.clone())]);
    // a write with the pin sends it; one without sends none
    let call = |expect| Invocation {
        source: SourceId::UNSAID,
        form: "cards-in-columns".into(),
        command: "card.move".into(),
        record: Some("c1".into()),
        args: Vec::new(),
        expect,
    };
    let writer = window.writer().expect("a writer");
    writer.invoke(&call(Some(token.clone()))).expect("with pin");
    writer.invoke(&call(None)).expect("without pin");
    assert_eq!(*seen.expected.lock().unwrap(), vec![Some(token), None]);
}

//! The way `linked` over made-up makers: the host knows exactly their modules, reads and writes them without a socket or a folder,
//! the module sees the person who runs the process under their system id, the version of a compiled catalog is compared as for a
//! folder, and a part the build cannot reach refuses the start before anything is made.
//!
//! Pattern: Test double (Fake module + Spy makers) behind `Maker`.
//!
//! A part without a maker being absent (the settings service) is a test of `sources/ways_tests.rs`.

#![cfg(all(feature = "linked", unix))]
#![allow(clippy::unused_async_trait_impl, clippy::unnecessary_literal_bound)] // the fake: nothing to await

use std::cell::RefCell;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use fs_components_words::{Args, Locale, TextId};
use fs_forms_run::Records;
use fs_interfaces::module::{
    Applied, Ask, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, CommandFacts, Context,
    Declaration, HiddenReason, ModuleCore, ModuleRead, Page, PageQuery, RecordView, Refusal,
    RightsRules, StepRef, Value, Verdict,
};
use fs_interfaces::object::{Keyed, LinkPlan, Registry, Stamped};
use fs_interfaces::owner::fake::person;
use fs_rpc::{CatalogFile, FixedPerson, Guarded, Made, Maker, Start};
use fs_starter::SystemPlaces;
use fs_starter_host::Registered;
use fs_starter_host::sources::{Limits, LinkedModules, ModuleSource, StarterSources};
use fs_types::{PersonRef, Utc};
use futures::future::LocalBoxFuture;

const ME: &str = "urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01";

const CARDS: &[CatalogFile] = &[
    CatalogFile::new(
        "manifest.mf2m",
        include_bytes!("data/person/catalog/texts/manifest.mf2m"),
    ),
    CatalogFile::new(
        "en.0ad27dc44881305e.mf2b",
        include_bytes!("data/person/catalog/texts/en.0ad27dc44881305e.mf2b"),
    ),
    CatalogFile::new(
        "de.764fc592a405b320.mf2b",
        include_bytes!("data/person/catalog/texts/de.764fc592a405b320.mf2b"),
    ),
    CatalogFile::new(
        "commands.json",
        br#"{"module":"cards","version":"0.1.0","contract_version":"0.1.0","contract":"cards","scope":"own-contract","requires":[{"module":"person"}],"commands":[{"capability":"card.move","call":"x","access":"write","help":{"topic":"t","text":{"en":"e","de":"d"}}}]}"#,
    ),
    CatalogFile::new(
        "forms.json",
        br#"[{"name":"cards-in-columns","version":"1.0","type":"Card","map":{"label":"title"},"fields":{"title":"text"}}]"#,
    ),
];

const PERSON: &[CatalogFile] = &[CatalogFile::new(
    "commands.json",
    br#"{"module":"person","version":"0.1.0","contract_version":"0.1.0","contract":"person","scope":"own-contract","commands":[{"capability":"card.move","call":"x","access":"write","help":{"topic":"t","text":{"en":"e","de":"d"}}}]}"#,
)];

/// What the makers and the module saw.
#[derive(Default)]
struct Seen {
    made: AtomicUsize,
    /// The system id (with whether the person acted themselves) and the person of every write.
    wrote: Mutex<Vec<(String, PersonRef)>>,
}

struct Cards {
    seen: Arc<Seen>,
    declared: Declaration,
    title: RefCell<String>,
}

struct AllowAll;

impl RightsRules for AllowAll {
    fn may(&self, _: &Ask<'_>) -> Verdict {
        Verdict::Allow
    }
    fn hidden(&self, _: &Context, _: &str, _: &str) -> Option<HiddenReason> {
        None
    }
}

impl ModuleRead for Cards {
    fn level(&self) -> u32 {
        2
    }
    fn provider(&self) -> &str {
        "test.cards"
    }
    fn rules(&self) -> &dyn RightsRules {
        &AllowAll
    }
    fn declared(&self) -> &Declaration {
        &self.declared
    }
    async fn page(&self, _: &Context, _: PageQuery) -> Result<Page, Refusal> {
        let mut record = RecordView::default();
        record.id = "c1".into();
        record.values = vec![Value::new("title", &self.title.borrow())];
        let mut page = Page::default();
        page.records = vec![record];
        Ok(page)
    }
    async fn blob(&self, _: &Context, _: &str, _: &str) -> Result<Blob, Refusal> {
        Ok(Blob::default())
    }
    async fn changes(&self, _: &Context, _: ChangesQuery) -> Result<ChangePage, Refusal> {
        Ok(ChangePage::default())
    }
    fn feed(&self, _: ChangeFeed) {}
}

impl ModuleCore for Cards {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        let who = sent.who();
        self.seen.wrote.lock().unwrap().push((
            format!("{:?} in_person={}", who.caller(), who.in_person()),
            who.person().clone(),
        ));
        *self.title.borrow_mut() = "moved".into();
        let mut applied = Applied::default();
        applied.record = "c1".into();
        Ok(applied)
    }
    async fn revert(&self, _: ClearedRevert<'_>, _: StepRef, _: Utc) -> Result<Applied, Refusal> {
        Ok(Applied::default())
    }
    async fn command_of(&self, _: &Context, _: &str) -> Result<Option<String>, Refusal> {
        Ok(None)
    }
}

struct Source(Guarded<Cards>);

impl fs_rpc::PerConnection for Source {
    fn bootstrap(&mut self, caller: &fs_rpc::Caller) -> capnp::capability::Client {
        self.0.bootstrap(caller)
    }
}

impl Made for Source {
    fn me(&self) -> Option<PersonRef> {
        Some(person(ME))
    }
}

struct Fake {
    key: &'static str,
    needs: &'static [&'static str],
    catalog: &'static [CatalogFile],
    seen: Arc<Seen>,
}

impl Keyed for Fake {
    fn key(&self) -> &str {
        self.key
    }
}

impl Maker for Fake {
    fn needs(&self) -> &[&str] {
        self.needs
    }
    fn catalog(&self) -> &'static [CatalogFile] {
        self.catalog
    }
    fn make(&self, start: Start) -> LocalBoxFuture<'_, io::Result<Box<dyn Made>>> {
        Box::pin(async move {
            self.seen.made.fetch_add(1, Ordering::SeqCst);
            let module = Cards {
                seen: Arc::clone(&self.seen),
                declared: Declaration::of(vec![CommandFacts::new("card.move", "Card", "Update")])
                    .map_err(|_| io::Error::other("declaration"))?,
                title: RefCell::new("first".into()),
            };
            Ok(if self.needs.is_empty() {
                let ports = start.ports_with(FixedPerson(person(ME)));
                Box::new(Source(Guarded::new(module, ports))) as Box<dyn Made>
            } else {
                Box::new(Guarded::new(module, start.ports()?)) as Box<dyn Made>
            })
        })
    }
}

fn makers(seen: &Arc<Seen>) -> Registry<dyn Maker> {
    let mut all: Registry<dyn Maker> = Registry::new();
    for (key, needs, catalog) in [
        ("person", &[][..], PERSON),
        ("cards", &["person"][..], CARDS),
    ] {
        all.register(Box::new(Fake {
            key,
            needs,
            catalog,
            seen: Arc::clone(seen),
        }))
        .unwrap();
    }
    all
}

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

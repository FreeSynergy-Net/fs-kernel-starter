//! The fake modules of `sources_linked.rs`: two made-up modules with compiled catalogs and their makers.
//!
//! Pattern: Test double (Fake module + Spy makers) behind `Maker`.

use std::cell::RefCell;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use fs_kernel_interfaces::decision::{Decide, Ruling};
use fs_kernel_interfaces::module::{
    Allowed, Applied, Ask, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, CommandFacts,
    Context, Declaration, Denied, HiddenReason, ModuleCore, ModuleRead, Page, PageQuery,
    RecordView, Refusal, RevisionToken, RightsRules, StepRef, Value,
};
use fs_kernel_interfaces::object::{CommandKey, Keyed, Registry, Stamped};
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_types::{CheckedName, KindName, PersonRef, Utc};
use fs_rpc::{CatalogFile, FixedPerson, Guarded, Made, Maker, Start};
use futures::future::LocalBoxFuture;

/// The revision the fake card serves (`RecordView.revision`).
pub const CARD_REVISION: &str = "rev-7";

pub const ME: &str = "urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01";

const CARDS: &[CatalogFile] = &[
    CatalogFile::new(
        "manifest.mf2m",
        include_bytes!("../data/person/catalog/texts/manifest.mf2m"),
    ),
    CatalogFile::new(
        "en.0ad27dc44881305e.mf2b",
        include_bytes!("../data/person/catalog/texts/en.0ad27dc44881305e.mf2b"),
    ),
    CatalogFile::new(
        "de.764fc592a405b320.mf2b",
        include_bytes!("../data/person/catalog/texts/de.764fc592a405b320.mf2b"),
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
pub struct Seen {
    pub made: AtomicUsize,
    /// The system id (with whether the person acted themselves) and the person of every write.
    pub wrote: Mutex<Vec<(String, PersonRef)>>,
    /// The precondition (`Invocation.expect`) of every write, as the module reads it.
    pub expected: Mutex<Vec<Option<RevisionToken>>>,
}

struct Cards {
    seen: Arc<Seen>,
    declared: Declaration,
    title: RefCell<String>,
}

struct AllowAll;

impl Decide<Ask<'_>> for AllowAll {
    type Yes = Allowed;
    type No = Denied;

    fn decide(&self, _: &Ask<'_>) -> Ruling<Allowed, Denied> {
        Ruling::Yes(Allowed::new())
    }
}

impl RightsRules for AllowAll {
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
        record.revision = Some(RevisionToken::from_wire_text(CARD_REVISION).expect("a wire token"));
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
        self.seen
            .expected
            .lock()
            .unwrap()
            .push(sent.command().what.expected_revision());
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
                declared: Declaration::of(vec![CommandFacts::new(
                    CommandKey::parse("card.move").expect("a command key"),
                    KindName::parse("Card").expect("a kind name"),
                    "Update",
                )])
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

pub fn makers(seen: &Arc<Seen>) -> Registry<dyn Maker> {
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

//! The door of the seat-link rows: a read-only module of two kinds (`Workflow`, `Note`) behind a REAL `Guarded` (fs-rpc 0.10.0), served on a socket.
//!
//! Pattern: Test double of the module only (the door around it is the real one).
#![allow(clippy::unused_async_trait_impl, clippy::unnecessary_literal_bound)]

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_kernel_interfaces::decision::{Decide, Ruling};
use fs_kernel_interfaces::module::{
    Actor, Allowed, Applied, Ask, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert,
    CommandFacts, Context, Declaration, Denied, HiddenReason, ModuleCore, ModuleRead, Page,
    PageQuery, RecordView, Refusal, RightsRules, StepRef, Value, Verdict,
};
use fs_kernel_interfaces::object::Stamped;
use fs_kernel_interfaces::owner::fake::person;
use fs_rpc::handled::ReadForms;
use fs_rpc::{AiReaderProfile, Caller, Guarded, NoPermits, Ports, Shipped};
use fs_kernel_types::Utc;
use fs_kernel_types::{CheckedName as _, KindName};

pub const WORKFLOWS: &str = "workflows@1.0.0";
pub const NOTES: &str = "notes@1.0.0";
const OWNER: &str = "urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01";

struct Rules;

impl<'a> Decide<Ask<'a>> for Rules {
    type Yes = Allowed;
    type No = Denied;
    fn decide(&self, _: &Ask<'a>) -> Verdict {
        Ruling::Yes(Allowed::new())
    }
}

impl RightsRules for Rules {
    fn hidden(&self, _: &Context, _: &str, field: &str) -> Option<HiddenReason> {
        (field == "secret").then_some(HiddenReason::NoRight)
    }
}

/// A read-only module of two kinds (`Workflow`, `Note`) with a read word each; counts the pages it served.
struct Shelf(Declaration, Arc<AtomicUsize>);

impl ModuleRead for Shelf {
    fn level(&self) -> u32 {
        3
    }
    fn provider(&self) -> &str {
        "test.shelf"
    }
    fn rules(&self) -> &dyn RightsRules {
        &Rules
    }
    fn declared(&self) -> &Declaration {
        &self.0
    }
    async fn page(&self, _: &Context, _: PageQuery) -> Result<Page, Refusal> {
        self.1.fetch_add(1, Ordering::SeqCst);
        let mut page = Page::default();
        page.records = (1..=2)
            .map(|n| {
                let mut r = RecordView::default();
                r.id = format!("r{n}");
                r.values = vec![
                    Value::new("title", &format!("t{n}")),
                    Value::new("secret", &format!("s{n}")),
                ];
                r
            })
            .collect();
        page.total = Some(2);
        Ok(page)
    }
    async fn blob(&self, _: &Context, _: &str, _: &str) -> Result<Blob, Refusal> {
        Err(Refusal::forbidden("no-blob"))
    }
    async fn changes(&self, _: &Context, _: ChangesQuery) -> Result<ChangePage, Refusal> {
        Ok(ChangePage::default())
    }
    fn feed(&self, _: ChangeFeed) {}
}

impl ModuleCore for Shelf {
    async fn apply(&self, _: &Stamped) -> Result<Applied, Refusal> {
        Err(Refusal::forbidden("read-only"))
    }
    async fn command_of(&self, _: &Context, _: &str) -> Result<Option<String>, Refusal> {
        Ok(None)
    }
    async fn revert(&self, _: ClearedRevert<'_>, _: StepRef, _: Utc) -> Result<Applied, Refusal> {
        Err(Refusal::forbidden("read-only"))
    }
}

/// The door, served on `socket` by its own thread until the returned sender is used. `list` is the allow list of `seat.ai.reader`; `ai` is the
/// human-only switch the door asks; `pages` counts the pages the module served (a page that is never asked stays 0).
pub fn serve(
    socket: &Path,
    list: &'static str,
    ai: bool,
    pages: &Arc<AtomicUsize>,
) -> std::sync::mpsc::Sender<()> {
    let (stop, stopped) = std::sync::mpsc::channel::<()>();
    let (ready, up) = std::sync::mpsc::channel::<()>();
    let socket = socket.to_owned();
    let pages = pages.clone();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("rt");
        tokio::task::LocalSet::new().block_on(&rt, async move {
            let ports = Ports::new(|_: &Caller| Actor::Person, |_: &Caller| Some(person(OWNER)))
                .with_permits(Shipped(
                    NoPermits,
                    AiReaderProfile::from_lines(list).expect("a list"),
                ))
                .with_ai_switch(move || ai)
                // without secret marks a door gives an AI seat NO values at all (fs-rpc A10); `secret` is the one struck field
                .with_secret_marks(|_: &str, path: &str| path == "secret")
                .with_stop_ki(|| false);
            let key = |k: &str| fs_kernel_types::CommandKey::parse(k).expect("key");
            let kind = |k: &str| KindName::parse(k).expect("kind");
            let declared = Declaration::of(vec![
                CommandFacts::new(key("workflow.list"), kind("Workflow"), "View").reading("list"),
                CommandFacts::new(key("note.list"), kind("Note"), "View").reading("list"),
            ])
            .expect("a declaration");
            let g = Guarded::new(Shelf(declared, pages), ports)
                .readable("Workflow", &ReadForms::new(WORKFLOWS, WORKFLOWS))
                .readable("Note", &ReadForms::new(NOTES, NOTES));
            let bound = fs_rpc::bind_socket(&socket).await.expect("bind");
            ready.send(()).expect("ready");
            let _ = fs_rpc::serve_callers(bound, g, async move {
                while stopped.try_recv().is_err() {
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                }
            })
            .await;
        });
    });
    up.recv().expect("the door is up");
    stop
}

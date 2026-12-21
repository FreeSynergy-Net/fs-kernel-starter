#![cfg(all(feature = "mcp", unix))]
//! The seat link over a REAL door: a `Guarded` (fs-rpc 0.10.0) around a tiny read-only module is served on a socket in the target folder of the build
//! (never `/tmp`), and `SocketSeatLink` narrows to the AI over it. A word of the kind that the profile `seat.ai.reader` lists is answered with the
//! rows (the secret field struck); an unlisted word and `form.read` are refused; a missing socket and a missing route are refused (fail closed).
//!
//! Pattern: Test (a real door served in-process on its own thread, the link as a client); no fake of the door.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use fs_connection_mcp::{ActorName, AiActor, Arguments, CommandKey, Voucher};
use fs_kernel_interfaces::decision::Decide;
use fs_kernel_interfaces::decision::Ruling;
use fs_kernel_interfaces::module::{
    Actor, Allowed, Applied, Ask, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert,
    CommandFacts, Context, Declaration, Denied, HiddenReason, ModuleCore, ModuleRead, Page,
    PageQuery, RecordView, Refusal, RightsRules, StepRef, Value, Verdict,
};
use fs_kernel_interfaces::object::Stamped;
use fs_kernel_interfaces::owner::fake::person;
use fs_rpc_seat::handled::ReadForms;
use fs_rpc_seat::{AiReaderProfile, Caller, Guarded, NoPermits, Ports, Shipped};
use fs_starter_host::mcp_adapters::{Route, Routes, SeatLink, SocketSeatLink};
use fs_types::Utc;
use fs_types::{CheckedName as _, KindName};

const FORM: &str = "shelf@1.0.0";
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

/// A read-only module with one kind (`Item`) and one read word (`shelf.list`).
struct Shelf(Declaration);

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

/// The door, served on `socket` by its own thread until the returned sender is dropped or used; `list` is the allow list of `seat.ai.reader`.
fn serve(socket: &Path, list: &'static str) -> std::sync::mpsc::Sender<()> {
    let (stop, stopped) = std::sync::mpsc::channel::<()>();
    let (ready, up) = std::sync::mpsc::channel::<()>();
    let socket = socket.to_owned();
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
                .with_ai_switch(|| true)
                // without secret marks a door gives an AI seat NO values at all (fs-rpc A10); `secret` is the one struck field
                .with_secret_marks(|_: &str, path: &str| path == "secret")
                .with_stop_ki(|| false);
            let declared = Declaration::of(vec![
                CommandFacts::new(
                    fs_types::CommandKey::parse("shelf.list").expect("key"),
                    KindName::parse("Item").expect("kind"),
                    "View",
                )
                .reading("list"),
            ])
            .expect("a declaration");
            let g =
                Guarded::new(Shelf(declared), ports).readable("Item", &ReadForms::new(FORM, FORM));
            let bound = fs_rpc_seat::bind_socket(&socket).await.expect("bind");
            ready.send(()).expect("ready");
            let _ = fs_rpc_seat::serve_callers(bound, g, async move {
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

fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("seat-link")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("folder");
    dir
}

fn link_to(dir: &Path, route: bool) -> SocketSeatLink {
    let routes = Routes::new();
    if route {
        routes.declare(
            &CommandKey::parse("shelf.list").expect("key"),
            Route {
                module: "shelf".into(),
                form: FORM.into(),
            },
        );
    }
    let dir = dir.to_owned();
    SocketSeatLink::over(
        routes,
        Arc::new(move |m: &str| Some(dir.join(format!("{m}.sock")))),
    )
}

fn actor() -> AiActor {
    AiActor::new(
        ActorName::parse("claude-test").expect("name"),
        Voucher::new("tester").expect("voucher"),
    )
}

fn call(
    link: &SocketSeatLink,
    key: &str,
) -> Result<fs_starter_host::mcp_adapters::LinkAnswer, fs_starter_host::mcp_adapters::LinkFault> {
    link.call(
        &actor(),
        &CommandKey::parse(key).expect("key"),
        &Arguments::empty(),
    )
}

#[test]
fn a_listed_read_word_gives_the_rows_and_strikes_the_secret() {
    let dir = folder("listed");
    let stop = serve(&dir.join("shelf.sock"), "shelf.list\n");
    let answer = call(&link_to(&dir, true), "shelf.list").expect("answered");
    let _ = stop.send(());
    let records = &answer
        .fields
        .iter()
        .find(|(n, _)| n == "records")
        .expect("records")
        .1;
    assert_eq!(records.as_array().map(Vec::len), Some(2));
    assert_eq!(records[0]["title"], "t1", "{records}");
    assert!(records[0].get("secret").is_none(), "{records}");
}

#[test]
fn an_unlisted_word_and_form_read_are_refused() {
    for (name, list) in [("unlisted", "other.list\n"), ("formread", "form.read\n")] {
        let dir = folder(name);
        let stop = serve(&dir.join("shelf.sock"), list);
        let refused = call(&link_to(&dir, true), "shelf.list").expect_err("refused");
        let _ = stop.send(());
        assert_eq!(refused.0, "forbidden", "{name}");
    }
}

#[test]
fn no_route_and_no_socket_are_refused_no_seat() {
    let dir = folder("none");
    assert_eq!(
        call(&link_to(&dir, false), "shelf.list")
            .expect_err("no route")
            .0,
        "no-seat"
    );
    assert_eq!(
        call(&link_to(&dir, true), "shelf.list")
            .expect_err("no socket")
            .0,
        "no-seat"
    );
}

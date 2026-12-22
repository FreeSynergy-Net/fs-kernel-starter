#![cfg(all(feature = "mcp", unix))]
//! The AI seat over a REAL door (MCP-1, order M1b part 2): a `Guarded` (fs-rpc 0.10.0, the dev-dependency `fs-rpc-seat`) around a tiny read-only
//! module is served on a socket in the target folder of the build (never `/tmp`). The whole bridge gate (`DeclaredCatalog` over a stock `workflow`
//! module folder, the starter's shipped allow list, `SeatDoor`, `SocketSeatLink`) is the client. Rows: `workflow.list` over the bridge answers rows
//! and strikes the secret field (the proof); narrowing is mandatory (a refused narrowing ends the call before any page); the narrowed client cannot
//! reach a read word outside the door's allow list, nor `form.read`; no route and no socket are refused (fail closed); the shipped list names
//! `workflow.list` and never `form.read`.
//!
//! Pattern: Test (a real door served in-process on its own thread, the gate as a client); no fake of the door.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_connection_mcp::{
    ActorName, AiActor, Arguments, CommandKey, DenyKinds, McpGate, RefusalCode, RouteTable,
    SeatDoor, SeatLink, SecretNames, SocketSeatLink, Switch, Voucher,
};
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
use fs_starter::SystemPlaces;
use fs_starter_host::mcp_adapters::{DeclaredCatalog, FileLedger, shipped_allow_list};
use fs_types::Utc;
use fs_types::{CheckedName as _, KindName};

const WORKFLOWS: &str = "workflows@1.0.0";
const NOTES: &str = "notes@1.0.0";
const OWNER: &str = "urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01";

/// The stock `workflow` module folder: `workflow.list` (read, kind Workflow) and `workflow.run` (write), with the form of the kind.
const COMMANDS: &str = r#"{ "module": "workflow", "version": "0.1.0", "contract": "workflow", "contract_version": "0.1.0", "scope": "own-contract", "form_source_level": 2, "provides": ["workflows"],
  "kinds": [ { "kind": "workflow", "object": "Workflow", "names": "name", "sets": [ { "set": "records.read", "version": 1 } ] } ],
  "commands": [
    { "capability": "workflow.list", "object": "Workflow", "activity": "Read", "access": "read", "label": "workflow.cmd.list", "params": [],
      "help": { "topic": "workflow-list", "text": { "en": "List the workflows.", "de": "Die Workflows auflisten." } } },
    { "capability": "workflow.run", "object": "Workflow", "activity": "Create", "access": "write", "label": "workflow.cmd.run", "params": [],
      "help": { "topic": "workflow-run", "text": { "en": "Run a workflow.", "de": "Einen Workflow starten." } } } ] }"#;
const FORMS: &str = r#"[ { "name": "workflows", "version": "1.0", "type": "Workflow", "map": { "title": "name" }, "fields": { "name": "text" } } ]"#;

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
fn serve(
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
            let key = |k: &str| fs_types::CommandKey::parse(k).expect("key");
            let kind = |k: &str| KindName::parse(k).expect("kind");
            let declared = Declaration::of(vec![
                CommandFacts::new(key("workflow.list"), kind("Workflow"), "View").reading("list"),
                CommandFacts::new(key("note.list"), kind("Note"), "View").reading("list"),
            ])
            .expect("a declaration");
            let g = Guarded::new(Shelf(declared, pages), ports)
                .readable("Workflow", &ReadForms::new(WORKFLOWS, WORKFLOWS))
                .readable("Note", &ReadForms::new(NOTES, NOTES));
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
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("folder");
    dir
}

/// The stock modules folder: the module `workflow` with its commands and its form.
fn stock(dir: &Path) -> PathBuf {
    let catalog = dir.join("modules/workflow/catalog");
    fs::create_dir_all(&catalog).expect("folder");
    fs::write(catalog.join("commands.json"), COMMANDS).expect("commands");
    fs::write(catalog.join("forms.json"), FORMS).expect("forms");
    dir.join("modules")
}

fn key(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("key")
}

fn actor() -> AiActor {
    AiActor::new(
        ActorName::parse("claude-test").expect("name"),
        Voucher::new("tester").expect("voucher"),
    )
}

struct On;
impl Switch for On {
    fn is_on(&self) -> bool {
        true
    }
}

fn sockets(dir: &Path) -> fs_connection_mcp::Sockets {
    let dir = dir.to_owned();
    Arc::new(move |m: &str| Some(dir.join(format!("{m}.sock"))))
}

/// The whole bridge over the stock folder, the shipped allow list and the link to the sockets of `dir`.
fn gate(dir: &Path) -> McpGate {
    let secrets = SecretNames::new();
    let routes = RouteTable::new();
    let catalog = DeclaredCatalog::over(
        Some(stock(dir)),
        None,
        SystemPlaces::standard(),
        secrets.clone(),
    )
    .with_routes(routes.clone());
    let link = SocketSeatLink::over(Arc::new(routes), sockets(dir));
    McpGate::new(
        Arc::new(catalog),
        Arc::new(SeatDoor::new(Arc::new(link), secrets)),
        Arc::new(On),
        Arc::new(shipped_allow_list().expect("the shipped list")),
        Arc::new(DenyKinds::default()),
        Arc::new(FileLedger::at(&dir.join("ledger.log"))),
    )
}

fn pages() -> Arc<AtomicUsize> {
    Arc::new(AtomicUsize::new(0))
}

#[test]
fn workflow_list_over_the_bridge_answers_rows_and_strikes_the_secret() {
    let dir = folder("proof");
    let seen = pages();
    let stop = serve(&dir.join("workflow.sock"), "workflow.list\n", true, &seen);
    let gate = gate(&dir);
    let listed = gate.list_tools(&actor()).expect("listed");
    let keys: Vec<&str> = listed.iter().map(|s| s.key().as_str()).collect();
    let answer = gate.call_tool(&actor(), &key("workflow.list"), &Arguments::empty());
    let _ = stop.send(());
    assert_eq!(
        keys,
        ["workflow.list"],
        "only the allowed read word is offered"
    );
    let records = answer.expect("answered").to_json();
    assert_eq!(
        records["records"].as_array().map(Vec::len),
        Some(2),
        "{records}"
    );
    assert_eq!(records["records"][0]["title"], "t1", "{records}");
    assert!(records["records"][0].get("secret").is_none(), "{records}");
    assert_eq!(seen.load(Ordering::SeqCst), 1);
}

#[test]
fn narrowing_is_mandatory_a_refused_narrowing_ends_the_call_before_any_page() {
    let dir = folder("switch-off");
    let seen = pages();
    // the door's switch is off: `narrowToAi` is refused; the wide (person) client would read, so the bridge must never fall back to it
    let stop = serve(&dir.join("workflow.sock"), "workflow.list\n", false, &seen);
    let refused = gate(&dir)
        .call_tool(&actor(), &key("workflow.list"), &Arguments::empty())
        .expect_err("refused");
    let _ = stop.send(());
    assert_eq!(refused.code(), RefusalCode::from_door("forbidden"));
    assert_eq!(
        seen.load(Ordering::SeqCst),
        0,
        "no page was read un-narrowed"
    );
}

#[test]
fn the_narrowed_client_cannot_reach_a_word_outside_the_allow_list_nor_form_read() {
    for (name, list) in [("outside", "workflow.list\n"), ("formread", "form.read\n")] {
        let dir = folder(name);
        let seen = pages();
        let stop = serve(&dir.join("workflow.sock"), list, true, &seen);
        let routes = RouteTable::new();
        for (word, form) in [("workflow.list", WORKFLOWS), ("note.list", NOTES)] {
            routes.declare(
                &key(word),
                fs_connection_mcp::Route {
                    module: "workflow".into(),
                    form: form.into(),
                },
            );
        }
        // the link is called directly (the gate would already refuse an unlisted word): the wall under test is the door behind the narrowed client
        let link = SocketSeatLink::over(Arc::new(routes), sockets(&dir));
        let outside = link.call(&actor(), &key("note.list"), &Arguments::empty());
        let formread = link.call(&actor(), &key("workflow.list"), &Arguments::empty());
        let _ = stop.send(());
        assert_eq!(outside.expect_err("note.list").0, "forbidden", "{name}");
        if name == "formread" {
            assert_eq!(formread.expect_err("form.read never clears").0, "forbidden");
            assert_eq!(seen.load(Ordering::SeqCst), 0, "{name}");
        } else {
            assert!(formread.is_ok(), "the listed word is answered");
            assert_eq!(seen.load(Ordering::SeqCst), 1, "only the listed word read");
        }
    }
}

#[test]
fn no_route_and_no_socket_are_refused_no_seat() {
    let dir = folder("none");
    let none = SocketSeatLink::over(Arc::new(RouteTable::new()), sockets(&dir));
    let refused = |link: &SocketSeatLink| {
        link.call(&actor(), &key("workflow.list"), &Arguments::empty())
            .expect_err("refused")
            .0
    };
    assert_eq!(refused(&none), "no-seat", "no route");
    let routes = RouteTable::new();
    routes.declare(
        &key("workflow.list"),
        fs_connection_mcp::Route {
            module: "workflow".into(),
            form: WORKFLOWS.into(),
        },
    );
    let unreachable = SocketSeatLink::over(Arc::new(routes), sockets(&dir));
    assert_eq!(refused(&unreachable), "no-seat", "no socket");
}

#[test]
fn the_shipped_allow_list_names_workflow_list_and_never_form_read_or_a_write() {
    let list = shipped_allow_list().expect("the shipped list");
    assert!(list.lists(&key("workflow.list")));
    for no in ["form.read", "workflow.run", "vault.lease"] {
        assert!(!list.lists(&key(no)), "{no}");
    }
}

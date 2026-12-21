#![cfg(feature = "mcp")]
//! The catalog and door adapters over REAL declared commands: the commands.json of the group module of the test data (read, write, people-only,
//! params), a vault module, and one parameter patched to the type `secret`. Every filter is the gate's; the door is a counting fake.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_connection_mcp::{
    ActorName, AiActor, Allowed, Arguments, Audience, Catalog, CommandKey, DenyKinds, Effect,
    FieldName, McpGate, ParamName, RefusalCode, Switch, Voucher,
};
use fs_starter::SystemPlaces;
use fs_starter_host::mcp_adapters::{
    DeclaredCatalog, FileLedger, LinkAnswer, LinkFault, Routes, SeatDoor, SeatLink, SecretNames,
};
use serde_json::{Value, json};

const GROUP: &str = include_str!("data/group-v0.2.1/catalog/commands.json");

const VAULT: &str = r#"{ "module": "vault", "version": "0.1.0", "contract": "vault", "contract_version": "0.1.0", "scope": "own-contract",
  "commands": [ { "capability": "vault.lease", "object": "Entry", "activity": "Read", "access": "read", "label": "vault.cmd.lease",
    "params": [ { "path": "entry", "type": "text", "label": "vault.entry" } ],
    "help": { "topic": "vault-lease", "text": { "en": "Use a secret.", "de": "Ein Geheimnis benutzen." } } } ] }"#;

fn modules(with_secret: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("a folder");
    let put = |module: &str, text: &str| {
        let folder = dir.path().join(module).join("catalog");
        fs::create_dir_all(&folder).expect("folder");
        fs::write(folder.join("commands.json"), text).expect("file");
    };
    let mut group: Value = serde_json::from_str(GROUP).expect("json");
    if with_secret {
        let list = group["commands"]
            .as_array_mut()
            .expect("commands")
            .iter_mut()
            .find(|c| c["capability"] == "group.list")
            .expect("group.list");
        list["params"][1]["type"] = json!("secret"); // `cursor`
    }
    put("group", &group.to_string());
    put("vault", VAULT);
    dir
}

fn catalog(dir: &Path, secrets: &SecretNames) -> DeclaredCatalog {
    DeclaredCatalog::over(
        Some(dir.to_path_buf()),
        None,
        SystemPlaces::standard(),
        secrets.clone(),
    )
}

fn key(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a key")
}

fn actor() -> AiActor {
    AiActor::new(
        ActorName::parse("tester").expect("a name"),
        Voucher::new("person").expect("a name"),
    )
}

#[test]
fn declared_commands_carry_kind_effect_audience_and_params() {
    let dir = modules(false);
    let all = catalog(dir.path(), &SecretNames::new()).commands();
    let find = |k: &str| all.iter().find(|s| s.key() == &key(k)).expect(k);
    let list = find("group.list");
    assert_eq!(list.effect(), Effect::Read);
    assert_eq!(list.audience(), Audience::Everyone);
    assert_eq!(list.kind().as_str(), "group");
    let names: Vec<&str> = list.params().iter().map(|p| p.name().as_str()).collect();
    assert_eq!(names, ["trash", "cursor", "limit"]);
    let create = find("group.create");
    assert_eq!(create.effect(), Effect::Write);
    assert_eq!(
        create.audience(),
        Audience::PeopleOnly,
        "human_only is never offered"
    );
    assert_eq!(find("vault.lease").kind().as_str(), "vault");
}

#[test]
fn a_folder_that_is_not_there_offers_nothing() {
    let none = catalog(Path::new("/nonexistent-mcp-folder"), &SecretNames::new()).commands();
    assert!(none.is_empty());
}

struct Counting {
    reached: AtomicUsize,
}
impl SeatLink for Counting {
    fn call(&self, _: &AiActor, _: &CommandKey, _: &Arguments) -> Result<LinkAnswer, LinkFault> {
        self.reached.fetch_add(1, Ordering::SeqCst);
        Ok(LinkAnswer {
            fields: vec![
                ("name".to_owned(), json!("Team")),
                ("cursor".to_owned(), json!("sealed-value")),
            ],
        })
    }
}

struct On;
impl Switch for On {
    fn is_on(&self) -> bool {
        true
    }
}

fn gate(dir: &Path, link: &Arc<Counting>, ledger: &Path) -> McpGate {
    let secrets = SecretNames::new();
    let cat = catalog(dir, &secrets);
    let _declared = cat.commands(); // reading the declarations fills the secret names
    McpGate::new(
        Arc::new(cat),
        Arc::new(SeatDoor::new(link.clone(), secrets)),
        Arc::new(On),
        Arc::new(Allowed::from_keys([
            key("group.list"),
            key("group.create"),
            key("vault.lease"),
        ])),
        Arc::new(DenyKinds::default()),
        Arc::new(FileLedger::at(ledger)),
    )
}

#[test]
fn secret_params_mark_the_answer_field_secret_and_the_gate_drops_it() {
    let dir = modules(true);
    let ledger = dir.path().join("ledger.log");
    let link = Arc::new(Counting {
        reached: AtomicUsize::new(0),
    });
    let gate = gate(dir.path(), &link, &ledger);
    let out = gate
        .call_tool(&actor(), &key("group.list"), &Arguments::empty())
        .expect("a read of the allow list passes");
    let json = out.to_json();
    assert_eq!(json["name"], "Team");
    assert!(json.get("cursor").is_none(), "secret field shown: {json}");
    assert_eq!(link.reached.load(Ordering::SeqCst), 1);
    // the same fields without the declaration are plain: the marking comes from the declared type, nothing else
    let plain = modules(false);
    let link2 = Arc::new(Counting {
        reached: AtomicUsize::new(0),
    });
    let gate2 = self::gate(plain.path(), &link2, &plain.path().join("l.log"));
    let shown = gate2
        .call_tool(&actor(), &key("group.list"), &Arguments::empty())
        .expect("passes")
        .to_json();
    assert_eq!(shown["cursor"], "sealed-value");
    let _unused = (FieldName::parse("x"), ParamName::parse("x"));
}

#[test]
fn people_only_write_and_vault_commands_are_refused_before_the_door() {
    let dir = modules(false);
    let link = Arc::new(Counting {
        reached: AtomicUsize::new(0),
    });
    let gate = gate(dir.path(), &link, &dir.path().join("ledger.log"));
    for (command, code) in [
        ("group.create", RefusalCode::PEOPLE_ONLY),
        ("vault.lease", RefusalCode::DENIED_KIND),
    ] {
        let refused = gate
            .call_tool(&actor(), &key(command), &Arguments::empty())
            .expect_err(command);
        assert_eq!(refused.code(), code, "{command}");
    }
    assert_eq!(
        link.reached.load(Ordering::SeqCst),
        0,
        "the door is not reached"
    );
    let listed: Vec<String> = gate
        .list_tools(&actor())
        .expect("on")
        .iter()
        .map(|s| s.key().as_str().to_owned())
        .collect();
    assert_eq!(listed, ["group.list"], "only the allowed read is offered");
}

#[cfg(unix)]
#[test]
fn the_ledger_file_is_private_append_only_and_holds_names_never_values() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = modules(false);
    let ledger = dir.path().join("state").join("ledger.log");
    let link = Arc::new(Counting {
        reached: AtomicUsize::new(0),
    });
    let gate = gate(dir.path(), &link, &ledger);
    let mut args = Arguments::empty();
    args.set(
        &ParamName::parse("limit").expect("name"),
        json!("VALUE-TO-HIDE"),
    );
    gate.call_tool(&actor(), &key("group.list"), &args)
        .expect("ok");
    let mode = fs::metadata(&ledger).expect("file").permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    let text = fs::read_to_string(&ledger).expect("read");
    assert_eq!(
        text.lines().count(),
        2,
        "admitted row and final row: {text}"
    );
    assert!(text.contains("actor=tester") && text.contains("voucher=person"));
    assert!(text.contains("command=group.list") && text.contains("arguments=limit"));
    assert!(!text.contains("VALUE-TO-HIDE"));
    let before = text.clone();
    gate.call_tool(&actor(), &key("group.list"), &Arguments::empty())
        .expect("ok");
    assert!(
        fs::read_to_string(&ledger)
            .expect("read")
            .starts_with(&before),
        "append only"
    );
}

#[test]
fn a_ledger_that_cannot_be_written_refuses_the_call_and_the_door_is_not_reached() {
    let dir = modules(false);
    let link = Arc::new(Counting {
        reached: AtomicUsize::new(0),
    });
    // the "file" is a folder: the append fails
    let gate = gate(dir.path(), &link, dir.path());
    let refused = gate
        .call_tool(&actor(), &key("group.list"), &Arguments::empty())
        .expect_err("refused");
    assert_eq!(refused.code(), RefusalCode::LEDGER_FAILED);
    assert_eq!(link.reached.load(Ordering::SeqCst), 0);
}

#[test]
fn without_a_seat_link_every_call_is_refused_no_seat() {
    use fs_starter_host::mcp_adapters::NoSeatLink;
    let dir = modules(false);
    let secrets = SecretNames::new();
    let gate = McpGate::new(
        Arc::new(catalog(dir.path(), &secrets)),
        Arc::new(SeatDoor::new(Arc::new(NoSeatLink), secrets)),
        Arc::new(On),
        Arc::new(Allowed::from_keys([key("group.list")])),
        Arc::new(DenyKinds::default()),
        Arc::new(FileLedger::at(&dir.path().join("l.log"))),
    );
    let refused = gate
        .call_tool(&actor(), &key("group.list"), &Arguments::empty())
        .expect_err("no link");
    assert_eq!(refused.code().as_str(), "no-seat");
}

#[test]
fn a_read_command_is_routed_to_the_form_of_its_kind_and_a_write_is_not() {
    let dir = modules(false);
    let forms = dir.path().join("group/catalog/forms.json");
    fs::write(
        &forms,
        r#"[ { "name": "groups", "version": "1.2", "type": "Group", "map": { "title": "name" }, "fields": { "name": "text" } } ]"#,
    )
    .expect("forms");
    let routes = Routes::new();
    let _all = catalog(dir.path(), &SecretNames::new())
        .with_routes(routes.clone())
        .commands();
    let route = routes.of(&key("group.list")).expect("routed");
    assert_eq!(
        (route.module.as_str(), route.form.as_str()),
        ("group", "groups@1.2.0")
    );
    assert!(
        routes.of(&key("group.create")).is_none(),
        "a write has no route"
    );
    assert!(
        routes.of(&key("vault.lease")).is_none(),
        "no form of its kind: no route"
    );
}

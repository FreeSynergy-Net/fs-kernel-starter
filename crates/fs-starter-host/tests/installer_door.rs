//! End to end over a real door (a module service as a process, `examples/fake_module/packages.rs`, the rules of fs-module-packages'
//! `single-record`: `package.install` is `expect: required`): the host's port of forms reads the record, shows what comes along, and
//! the yes sends the command. The right revision is accepted, a stale one is refused `set-changed`, and a command the door did not
//! offer is never sent.
//!
//! Pattern: Scenario test (given a record, when the person says yes, then the door decides).
//!
//! Unix only: the packages module is a thing of the system package manager (rpm), and the shared test module holds a lock on Windows
//! that cannot live in the `static` of this file.
#![cfg(unix)]

mod support;
use std::sync::OnceLock;

use fs_forms_run::{ActionState, Companions, ReferencedAction, Sources as _, accepted, refused};
use fs_kernel_interfaces::module::{RecordId, TargetType};
use fs_starter_host::read_package;
use fs_starter_host::sources::{ReferencedActions as _, StarterSources};
use support::inproc::{InProc, read_log, setup};

const FORMS: &str = r#"[{"name":"single-record","version":"1.2.0","type":"Package","map":{"item":"Package","label":"label","fields":["state","with"]},"fields":{"label":"text","state":"text","with":"text"}}]"#;

fn command(key: &str, access: &str) -> String {
    format!(
        r#"{{"capability":"{key}","call":"FormSource.invoke","access":"{access}","help":{{"topic":"t","text":{{"en":"e","de":"d"}}}}}}"#
    )
}

/// The one module of this binary and the sources of a program that names `Package` as a type of it.
fn sources() -> (&'static InProc, StarterSources) {
    static MODULE: OnceLock<InProc> = OnceLock::new();
    let module = MODULE.get_or_init(|| {
        let commands = format!(
            r#"{{"module":"packages","version":"0.1.0","contract_version":"0.1.0","contract":"packages","scope":"own-contract","commands":[{},{}]}}"#,
            command("package.install", "write"),
            command("package.uninstall", "delete"),
        );
        setup("packages", FORMS, &commands, 20_000)
    });
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("scaffold.toml"),
        "[program]\nname = \"installer\"\n[[module]]\nname = \"packages\"\nkind = \"standard\"\n\
         [[type]]\nname = \"Package\"\nmodule = \"packages\"\n",
    )
    .unwrap();
    let package = read_package(dir.path()).unwrap().expect("a package");
    let sources = module
        .sources
        .clone()
        .declaring(package.modules)
        .typed(package.types);
    (module, sources)
}

fn id(name: &str) -> RecordId {
    RecordId::parse(name).unwrap()
}

fn package() -> TargetType {
    TargetType::parse("Package").unwrap()
}

/// The buttons the window would draw for the record `name`.
fn actions(s: &StarterSources, name: &str) -> Vec<ReferencedAction> {
    s.referenced_actions().actions(&package(), &id(name))
}

fn named(companions: &Companions) -> Vec<&str> {
    companions
        .all()
        .iter()
        .map(|c| c.record().as_str())
        .collect()
}

/// The yes of the confirm step of `action`.
fn yes(action: &ReferencedAction) -> fs_forms_run::RequestAnswer {
    let shown = action.brings().expect("it asks first");
    match action.state() {
        ActionState::Enabled(invoke) => invoke.invoke(shown),
        ActionState::Disabled(_) => panic!("off"),
    }
}

/// The commands that arrived at the door for `record`.
fn sent(record: &str) -> Vec<String> {
    std::fs::read_to_string(read_log()).map_or_else(
        |_| Vec::new(),
        |t| {
            t.lines()
                .filter(|l| l.starts_with("invoked ") && l.split(' ').nth(2) == Some(record))
                .map(str::to_owned)
                .collect()
        },
    )
}

#[test]
fn the_revision_the_person_saw_is_accepted() {
    let (_, s) = sources();
    let all = actions(&s, "fs-app");
    assert_eq!(all.len(), 1, "install only");
    assert_eq!(named(all[0].brings().unwrap()), ["fs-lib-a"]);
    assert_eq!(
        sent("fs-app"),
        Vec::<String>::new(),
        "drawing sends nothing"
    );
    assert_eq!(yes(&all[0]), accepted());
    assert_eq!(
        sent("fs-app"),
        ["invoked package.install fs-app seen:fs-app"]
    );
}

#[test]
fn a_set_that_changed_since_the_read_is_refused_set_changed() {
    let (_, s) = sources();
    let all = actions(&s, "fs-moved");
    assert_eq!(yes(&all[0]), refused("set-changed"));
    assert_eq!(sent("fs-moved"), ["invoked package.install fs-moved old"]);
}

#[test]
fn a_yes_to_another_set_than_the_one_shown_sends_nothing() {
    let (_, s) = sources();
    let all = actions(&s, "fs-other");
    let ActionState::Enabled(invoke) = all[0].state() else {
        panic!("off")
    };
    assert_eq!(
        invoke.invoke(&Companions::default()),
        refused("set-changed")
    );
    assert_eq!(sent("fs-other"), Vec::<String>::new());
}

#[test]
fn a_list_without_a_revision_is_off_and_sends_nothing() {
    let (_, s) = sources();
    let all = actions(&s, "fs-blind");
    assert!(matches!(all[0].state(), ActionState::Disabled(_)));
    assert_eq!(sent("fs-blind"), Vec::<String>::new());
}

#[test]
fn a_removal_asks_first_without_a_list_and_without_a_revision() {
    let (_, s) = sources();
    let all = actions(&s, "fs-here");
    let remove = &all[0];
    assert_eq!(named(remove.brings().expect("it asks")), Vec::<&str>::new());
    assert_eq!(sent("fs-here"), Vec::<String>::new());
    assert_eq!(yes(remove), accepted());
    assert_eq!(sent("fs-here"), ["invoked package.uninstall fs-here "]);
}

#[test]
fn a_command_the_door_did_not_offer_is_not_sent() {
    let (_, s) = sources();
    // the door offers install for an absent package and remove for an installed one
    let absent = s.look(&package(), &id("fs-fresh")).unwrap();
    let installed = s.look(&package(), &id("fs-here")).unwrap();
    let not_offered = installed.offered()[0].clone();
    assert_eq!(not_offered.command().as_str(), "packages.package.uninstall");
    let no = s.send(&absent, &not_offered, &[]).unwrap_err();
    assert_eq!(no.code, "ref-action-not-offered");
    assert_eq!(sent("fs-fresh"), Vec::<String>::new());
}

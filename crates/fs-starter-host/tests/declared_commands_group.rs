//! The group module declares `group.*` capabilities (`catalog/commands.json` of fs-module-group v0.2.1); with fs-interfaces 0.6.13 the
//! contract reader knows them, so the records of the real connection answer what the module says instead of `command-capability-unknown`.
//! The file is the real, unchanged `catalog/commands.json` of fs-module-group tag v0.2.1 (`tests/data/group-v0.2.1/catalog/`).
//!
//! Pattern: Fixture (a module folder with the real catalog file, the fake as its service) + Tolerant Reader (the contract reader).

mod support;
use fs_forms_run::{Access, Records, SourceId};
use support::inproc::setup;

const FORMS: &str = r#"[{"name":"rows","version":"1.0","type":"Group","map":{"label":"name"},"fields":{"name":"text"}}]"#;
const COMMANDS: &str = include_str!("data/group-v0.2.1/catalog/commands.json");

#[test]
fn the_group_commands_come_from_its_commands_json() {
    let s = setup("group", FORMS, COMMANDS, 300);
    let records = s
        .sources
        .connect_held("group@>=0.1.0, <0.2.0", |_| {})
        .expect("read and hold");
    for capability in [
        "group.create",
        "group.update",
        "group.delete",
        "group.restore",
        "group.member.add",
        "group.member.role",
        "group.member.remove",
        "group.get",
        "group.list",
        "group.search",
        "group.member.list",
    ] {
        assert!(
            records.command_decl(SourceId::UNSAID, capability).is_some(),
            "{capability} is declared by the module"
        );
    }
    let delete = records
        .command_decl(SourceId::UNSAID, "group.delete")
        .expect("group.delete is declared");
    assert_eq!(delete.access, Some(Access::Delete));
    assert!(
        records
            .command_decl(SourceId::UNSAID, "group.nothing")
            .is_none()
    );
}

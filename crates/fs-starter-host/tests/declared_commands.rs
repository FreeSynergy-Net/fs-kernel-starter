//! The commands a module declares (`catalog/commands.json`) reach the records of the REAL connection: `FormRecords::declared` is filled
//! from the file of the module (through the reader of the contract), so `Records::command_decl` and `command_params` answer what the
//! module says (the dialog of `task.edit`, the question before `task.delete`), not the locked default of a host that read nothing.
//! The file is the real, unchanged `catalog/commands.json` of fs-modules-planning main 519b0f3e (`tests/data/planning-main-7db66a33/catalog/`,
//! the same bytes: `diff -r` against the checkout of 519b0f3e is empty).
//!
//! Mutant: `declared` left empty in `read_up` (`service.rs`) = both tests red.
//!
//! Pattern: Fixture (a module folder with the real catalog file, the fake as its service) + Tolerant Reader (the contract reader).

mod support;
use fs_forms_run::{Access, Records, SourceId};
use support::inproc::setup;

const FORMS: &str = r#"[{"name":"cards-in-columns","version":"1.0","type":"Card","map":{"label":"title"},"fields":{"title":"text"}}]"#;
const COMMANDS: &str =
    include_str!("../../../tests/data/planning-main-7db66a33/catalog/commands.json");

#[test]
fn the_dialogs_of_planning_come_from_its_commands_json() {
    let s = setup("planning", FORMS, COMMANDS, 300);
    let records = s
        .sources
        .connect_held("planning@>=0.0.1, <0.1.0", |_| {})
        .expect("read and hold");
    let edit = records
        .command_decl(SourceId::UNSAID, "task.edit")
        .expect("task.edit is declared by the module");
    let names: Vec<&str> = edit.params.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["title", "description", "due", "priority"]);
    assert_eq!(
        records.command_params(SourceId::UNSAID, "task.edit").len(),
        4
    );
    let delete = records
        .command_decl(SourceId::UNSAID, "task.delete")
        .expect("task.delete is declared by the module");
    assert_eq!(
        delete.access,
        Some(Access::Delete),
        "what it does to the data"
    );
    assert!(
        records
            .command_params(SourceId::UNSAID, "task.delete")
            .is_empty()
    );
    // a command the module does not declare asks nothing
    assert!(
        records
            .command_decl(SourceId::UNSAID, "task.nothing")
            .is_none()
    );
}

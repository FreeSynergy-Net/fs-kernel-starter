//! The write of the frontend choice over the settings door, on settings with a memory store (the kit of fs-settings): the person's own
//! program may write its own profile; a bot seat and another program's scope are refused. NOT covered here: the real settings
//! module over a socket (its own check from the peer of the connection); that needs the installed service.
//!
//! Pattern: none - tests.

use std::sync::Arc;

use fs_components_styles::theme_registry::{MemoryRegistry, Origin};
use fs_settings::{Actor, MemoryStore, NoSystem, Settings};

use super::*;
use crate::frontend_read::stored;
use crate::look_read::catalog_with_frontends;

fn settings(program: &str) -> Settings {
    let installed = ["calendar", "board"].map(str::to_owned);
    Settings::open(
        ProgramName::new(program).expect("program"),
        catalog_with_frontends(&MemoryRegistry::new(Origin::System), &installed).expect("catalog"),
        Arc::new(MemoryStore::default()),
        Arc::new(NoSystem),
    )
}

fn program(name: &str) -> ProgramName {
    ProgramName::new(name).expect("program")
}

#[test]
fn the_person_s_own_program_keeps_the_choice_in_its_own_profile() {
    let s = settings("calendars");
    SettingsService::write(&s, &program("calendars"), "board").expect("kept");
    assert_eq!(stored(&s).as_deref(), Some("board"));
}

#[test]
fn a_value_that_is_not_a_frontend_of_the_list_is_refused_and_nothing_changes() {
    let s = settings("calendars");
    let refused = SettingsService::write(&s, &program("calendars"), "ghost").expect_err("refused");
    assert_eq!(refused.code, SWITCH_FAILED);
    assert_eq!(stored(&s), None);
}

#[test]
fn the_scope_of_another_program_is_refused() {
    let s = settings("calendars");
    let refused = SettingsService::write(&s, &program("tasks"), "board").expect_err("refused");
    assert_eq!(refused.code, SWITCH_FAILED);
    assert_eq!(stored(&s), None);
}

#[test]
fn a_bot_seat_gets_no_write_token_for_the_same_ask() {
    let s = settings("calendars");
    let key = ShellSettings::key(FRONTEND).expect("key");
    let scope = WriteScope::Program(program("calendars"));
    let written = Written::new("board");
    let ask = WriteAsk::change(&key, &scope, NewValue::Set(&written));
    assert!(
        Surface::new(&s, Actor::Bot)
            .writable(&ask)
            .granted()
            .is_none()
    );
    assert!(
        Surface::new(&s, Actor::Person)
            .writable(&ask)
            .granted()
            .is_none(),
        "a claimed actor only reads"
    );
    assert!(
        Surface::own(&s).writable(&ask).granted().is_some(),
        "the own program is the person"
    );
    assert_eq!(stored(&s), None, "asking wrote nothing");
}

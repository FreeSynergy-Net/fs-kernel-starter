//! SN-3/SN-4: who may change a setting. The lock and the global-only rule refuse the same way on the token path and
//! through the old `save` methods; a program value under global-only is kept, skipped and restored.
mod support;

use std::sync::Arc;

use fs_settings::{
    Actor, Admin, Catalog, Declaration, GroupId, Kind, Layer, LockRights, MemoryStore, NewValue,
    NoSystem, Owner, OwnerKind, Place, ProgramName, ProgramRule, ProgramRules, Raw, Scope,
    SettingKey, Settings, SettingsStore, Surface, Target, Value, WriteAsk, WriteScope,
};
use fs_types::value_kind::Written;
use support::write::{own_scope, token};
use support::{choice, key, name, open, program};

use fs_settings::STYLE;

struct AllowAll;

impl LockRights for AllowAll {
    fn can_lock(&self, _key: &SettingKey) -> bool {
        true
    }
}

fn admin(store: &MemoryStore, of: &Settings) -> Admin {
    Admin {
        store: Arc::new(store.clone()),
        rights: Arc::new(AllowAll),
        by: support::iri("admin"),
        clock: support::clock,
        catalog: of.catalog().clone(),
    }
}

fn codes(view: &Surface<'_>, key: &SettingKey, scope: &WriteScope, text: &str) -> Vec<String> {
    let written = Written::new(text);
    let ask = WriteAsk::change(key, scope, NewValue::Set(&written));
    match view.writable(&ask) {
        fs_kernel_decision::Ruling::No(reasons) => reasons
            .iter()
            .map(|r| fs_kernel_decision::Why::code(r).to_string())
            .collect(),
        fs_kernel_decision::Ruling::Yes(_) => vec!["yes".to_owned()],
        fs_kernel_decision::Ruling::Nothing => vec!["nothing".to_owned()],
        fs_kernel_decision::Ruling::NotYet(_) => vec!["not-yet".to_owned()],
    }
}

#[test]
fn a_locked_key_is_refused_on_every_path() {
    let store = MemoryStore::new();
    let a = open("tasks", &store);
    let style = key(STYLE);
    admin(&store, &a)
        .lock(&style, &choice("calm"), "house style")
        .unwrap();
    let before = store.stamp();
    for scope in [own_scope(), WriteScope::Global] {
        assert_eq!(
            codes(&Surface::own(&a), &style, &scope, "craft"),
            ["settings.locked"]
        );
        assert!(token(&a, &style, &scope, "craft").is_none());
    }
    for target in [Target::ThisProgram, Target::AllPrograms] {
        for value in [Some(choice("craft")), None] {
            let a_err = a.save(&style, value.as_ref(), target).unwrap_err();
            let s_err = Surface::own(&a)
                .save(&style, value.as_ref(), target)
                .unwrap_err();
            assert_eq!((name(&a_err), name(&s_err)), ("locked", "locked"));
        }
    }
    assert_eq!(store.stamp(), before, "nothing was written");
}

#[test]
fn a_global_only_key_is_refused_for_a_program_on_every_path() {
    let store = MemoryStore::new();
    let style = key(STYLE);
    store.set_program_rules(ProgramRules::default().with(style.clone(), ProgramRule::GlobalOnly));
    let a = open("tasks", &store);
    let before = store.stamp();
    assert_eq!(
        codes(&Surface::own(&a), &style, &own_scope(), "craft"),
        ["settings.global-only"]
    );
    for value in [Some(choice("craft")), None] {
        let a_err = a
            .save(&style, value.as_ref(), Target::ThisProgram)
            .unwrap_err();
        let s_err = Surface::own(&a)
            .save(&style, value.as_ref(), Target::ThisProgram)
            .unwrap_err();
        assert_eq!((name(&a_err), name(&s_err)), ("global-only", "global-only"));
    }
    assert_eq!(store.stamp(), before, "nothing was written");
    // for all programs it is what it says: changed globally
    a.save(&style, Some(&choice("craft")), Target::AllPrograms)
        .unwrap();
    assert_eq!(a.get(&style).unwrap().from, Layer::Person);
}

#[test]
fn every_reason_is_kept() {
    let store = MemoryStore::new();
    let style = key(STYLE);
    store.set_program_rules(ProgramRules::default().with(style.clone(), ProgramRule::GlobalOnly));
    let a = open("tasks", &store);
    admin(&store, &a)
        .lock(&style, &choice("calm"), "house style")
        .unwrap();
    assert_eq!(
        codes(&Surface::own(&a), &style, &own_scope(), "nope"),
        [
            "settings.locked",
            "settings.global-only",
            "settings.does-not-fit"
        ]
    );
}

#[test]
fn a_program_value_under_global_only_is_kept_skipped_and_restored() {
    let store = MemoryStore::new();
    let a = open("tasks", &store);
    let style = key(STYLE);
    a.save(&style, Some(&choice("craft")), Target::ThisProgram)
        .unwrap();
    store.set_program_rules(ProgramRules::default().with(style.clone(), ProgramRule::GlobalOnly));
    a.refresh();
    assert_eq!(a.get(&style).unwrap().from, Layer::Default, "skipped");
    let own = Scope::Program(program("tasks"));
    assert_eq!(
        store.profile(&own, Place::Profile, 0).values.get(&style),
        Some(&Raw::Str("craft".to_owned())),
        "kept"
    );
    store.set_program_rules(ProgramRules::default());
    a.refresh();
    let e = a.get(&style).unwrap();
    assert_eq!((e.value, e.from), (choice("craft"), Layer::Program));
}

#[test]
fn the_floor_of_a_declaration_cannot_be_lifted() {
    let key = SettingKey::new(&Owner::new(OwnerKind::Program, "tasks").unwrap(), "sync").unwrap();
    let declared = Declaration::new(
        key.clone(),
        Kind::Flag,
        Value::Flag(false),
        GroupId::new("calendar").unwrap(),
    )
    .global_by_nature();
    let may = ProgramRules::default().with(key.clone(), ProgramRule::May);
    assert_eq!(may.for_declaration(&declared), ProgramRule::GlobalOnly);
    let store = MemoryStore::new();
    store.set_program_rules(may);
    let a = Settings::open(
        program("tasks"),
        Catalog::of(vec![declared]).unwrap(),
        Arc::new(store.clone()),
        Arc::new(NoSystem),
    );
    let e = a
        .save(&key, Some(&Value::Flag(true)), Target::ThisProgram)
        .unwrap_err();
    assert_eq!(name(&e), "global-only");
}

#[test]
fn two_rows_for_one_key_give_the_stricter() {
    let style = key(STYLE);
    let rules: ProgramRules = [
        (style.clone(), ProgramRule::GlobalOnly),
        (style.clone(), ProgramRule::May),
    ]
    .into_iter()
    .collect();
    assert_eq!(rules.rule(&style), ProgramRule::GlobalOnly);
}

#[test]
fn the_door_facts_come_before_every_rule() {
    let store = MemoryStore::new();
    let a = open("tasks", &store);
    let style = key(STYLE);
    for actor in [Actor::Person, Actor::Bot] {
        assert_eq!(
            codes(&Surface::new(&a, actor), &style, &own_scope(), "craft"),
            ["settings.no-right"],
            "a claimed actor only reads"
        );
    }
    let other = WriteScope::Program(ProgramName::new("calendars").unwrap());
    assert_eq!(
        codes(&Surface::own(&a), &style, &other, "craft"),
        ["settings.no-right"],
        "no handle writes another program's part"
    );
    let foreign = SettingKey::parse("program.calendars.week-start").unwrap();
    assert_eq!(
        codes(&Surface::own(&a), &foreign, &own_scope(), "2"),
        ["nothing"]
    );
    let state = WriteAsk::state(&style, &WriteScope::Global);
    assert!(Surface::own(&a).writable(&state).granted().is_none());
    assert!(
        Surface::own(&a)
            .editable(&style, &WriteScope::Global)
            .granted()
            .is_some()
    );
}

#[test]
fn a_token_is_no_lease_and_belongs_to_its_handle() {
    let store = MemoryStore::new();
    let a = open("tasks", &store);
    let b = open("tasks", &store);
    let style = key(STYLE);
    let e = b
        .save_writable(token(&a, &style, &own_scope(), "craft").unwrap())
        .unwrap_err();
    assert_eq!(name(&e), "no-right", "another handle");
    let go = token(&a, &style, &own_scope(), "craft").unwrap();
    let e = Surface::new(&a, Actor::Person)
        .save_writable(go)
        .unwrap_err();
    assert_eq!(name(&e), "no-right", "a view that may not write");
    let go = token(&a, &style, &own_scope(), "craft").unwrap();
    store.set_program_rules(ProgramRules::default().with(style.clone(), ProgramRule::GlobalOnly));
    assert_eq!(name(&a.save_writable(go).unwrap_err()), "global-only");
    store.set_program_rules(ProgramRules::default());
    let go = token(&a, &style, &own_scope(), "craft").unwrap();
    admin(&store, &a)
        .lock(&style, &choice("calm"), "house style")
        .unwrap();
    assert_eq!(name(&a.save_writable(go).unwrap_err()), "locked");
    let own = Scope::Program(program("tasks"));
    assert!(store.profile(&own, Place::Profile, 0).values.is_empty());
}

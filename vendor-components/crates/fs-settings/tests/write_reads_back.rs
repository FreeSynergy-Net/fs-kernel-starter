//! SN-3/SN-4: what a write accepts is what a read gives back (moved out of `write_permission.rs`).
mod support;

use std::sync::Arc;

use fs_settings::{
    Catalog, Declaration, GroupId, Kind, MemoryStore, NoSystem, Owner, OwnerKind, SettingKey,
    Settings, Target, Value,
};
use fs_types::value_kind::{ValueKind, Written};
use support::write::{own_scope, token};
use support::{name, program};

#[test]
fn what_is_written_reads_back() {
    let owner = Owner::new(OwnerKind::Program, "tasks").unwrap();
    let k = |n: &str| SettingKey::new(&owner, n).unwrap();
    let group = || GroupId::new("calendar").unwrap();
    let catalog = Catalog::of(vec![
        Declaration::new(
            k("title"),
            Kind::Text { max_chars: 8 },
            Value::Text("a".to_owned()),
            group(),
        ),
        Declaration::new(k("on"), Kind::Flag, Value::Flag(false), group()),
        Declaration::new(
            k("look"),
            Kind::Choice {
                keys: vec!["calm".to_owned()],
            },
            Value::Choice("calm".to_owned()),
            group(),
        ),
    ])
    .unwrap();
    let kind = catalog.get(&k("look")).unwrap().kind.clone();
    assert!(kind.check(&Written::new("calm")).is_ok());
    assert!(
        kind.check(&Written::new(" calm")).is_err(),
        "keys are exact"
    );
    let store = MemoryStore::new();
    let a = Settings::open(
        program("tasks"),
        catalog,
        Arc::new(store.clone()),
        Arc::new(NoSystem),
    );
    let write = |n: &str, text: &str| {
        let go = token(&a, &k(n), &own_scope(), text)?;
        a.save_writable(go).unwrap();
        Some(a.get(&k(n)).unwrap())
    };
    assert_eq!(
        write("title", "").unwrap().value,
        Value::Text(String::new())
    );
    assert_eq!(
        write("title", "  x ").unwrap().value,
        Value::Text("x".to_owned())
    );
    assert_eq!(write("on", "yes").unwrap().value, Value::Flag(true));
    assert!(write("title", "a\nb").is_none());
    assert!(write("title", "123456789").is_none());
    assert!(write("look", " calm").is_none());
    // the old save keeps the type of a typed value: a text is no yes/no
    let e = a
        .save(
            &k("on"),
            Some(&Value::Text("true".to_owned())),
            Target::ThisProgram,
        )
        .unwrap_err();
    assert_eq!(name(&e), "wrong-type");
}

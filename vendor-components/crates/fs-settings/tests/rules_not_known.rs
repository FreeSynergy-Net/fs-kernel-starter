//! A store that cannot say the program rules: every way to a program change is shut, with its own reason; reading,
//! the effective value and the change for all programs stay as they are.
mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fs_kernel_decision::{Reasons, Ruling, Why};
use fs_settings::{
    Coded, Health, IndexFn, Instance, KnownRules, Layer, MemoryStore, NewValue, NoSystem, Place,
    ProfileSet, ProgramRules, Raw, STYLE, Scope, SettingCode, SettingKey, SettingWhy, Settings,
    SettingsStore, Snapshot, Stamp, Surface, Target, WriteAsk, WriteScope,
};
use fs_types::value_kind::Written;
use support::write::{own_scope, token};
use support::{catalog, choice, key, name, program};

/// A memory store whose rules can stop being known.
#[derive(Clone, Default)]
struct Silent {
    inner: MemoryStore,
    unknown: Arc<AtomicBool>,
}

impl Silent {
    fn open(&self) -> Settings {
        let s = Settings::open(
            program("tasks"),
            catalog("tasks"),
            Arc::new(self.clone()),
            Arc::new(NoSystem),
        );
        s.refresh();
        s
    }

    fn fall_silent(&self) {
        self.unknown.store(true, Ordering::SeqCst);
    }
}

impl SettingsStore for Silent {
    fn stamp(&self) -> Stamp {
        self.inner.stamp()
    }
    fn health(&self) -> Health {
        self.inner.health()
    }
    fn instance(&self) -> Instance {
        self.inner.instance()
    }
    fn program_rules(&self) -> ProgramRules {
        self.inner.program_rules()
    }
    fn known_rules(&self) -> KnownRules {
        if self.unknown.load(Ordering::SeqCst) {
            KnownRules::NotKnown
        } else {
            self.inner.known_rules()
        }
    }
    fn profile(&self, s: &Scope, p: Place, id: u64) -> Snapshot {
        self.inner.profile(s, p, id)
    }
    fn write(
        &self,
        s: &Scope,
        p: Place,
        id: u64,
        k: &SettingKey,
        r: Option<&Raw>,
    ) -> Result<(), Coded<SettingCode>> {
        self.inner.write(s, p, id, k, r)
    }
    fn clear(&self, s: &Scope, id: u64) -> Result<(), Coded<SettingCode>> {
        self.inner.clear(s, id)
    }
    fn index(&self) -> (ProfileSet<u64>, Vec<Coded<SettingCode>>) {
        self.inner.index()
    }
    fn update_index(&self, f: &mut IndexFn<'_>) -> Result<ProfileSet<u64>, Coded<SettingCode>> {
        self.inner.update_index(f)
    }
}

fn codes<Y>(ruling: &Ruling<Y, Reasons<SettingWhy>>) -> Vec<String> {
    match ruling {
        Ruling::No(reasons) => reasons.iter().map(|r| r.code().to_string()).collect(),
        Ruling::Yes(_) => vec!["yes".to_owned()],
        Ruling::Nothing => vec!["nothing".to_owned()],
        Ruling::NotYet(_) => vec!["not-yet".to_owned()],
    }
}

#[test]
fn every_way_to_a_program_change_is_shut() {
    let store = Silent::default();
    let a = store.open();
    let style = key(STYLE);
    store.fall_silent();
    let before = store.stamp();
    let view = Surface::own(&a);
    let own = own_scope();
    let shut = ["settings.rules-not-known"];
    assert_eq!(codes(&view.editable(&style, &own)), shut);
    let written = Written::new("craft");
    for new in [NewValue::Set(&written), NewValue::Reset] {
        let ask = WriteAsk::change(&style, &own, new);
        assert_eq!(codes(&view.writable(&ask)), shut);
    }
    for value in [Some(choice("craft")), None] {
        let a_err = a
            .save(&style, value.as_ref(), Target::ThisProgram)
            .unwrap_err();
        let s_err = view
            .save(&style, value.as_ref(), Target::ThisProgram)
            .unwrap_err();
        assert_eq!(
            (name(&a_err), name(&s_err)),
            ("rules-not-known", "rules-not-known")
        );
    }
    assert_eq!(store.stamp(), before, "nothing was written");
}

#[test]
fn a_token_from_before_is_refused_on_both_save_paths() {
    let store = Silent::default();
    let a = store.open();
    let style = key(STYLE);
    let first = token(&a, &style, &own_scope(), "craft").unwrap();
    let second = token(&a, &style, &own_scope(), "craft").unwrap();
    store.fall_silent();
    let before = store.stamp();
    let e = a.save_writable(first).unwrap_err();
    assert_eq!(name(&e), "rules-not-known");
    let e = Surface::own(&a).save_writable(second).unwrap_err();
    assert_eq!(name(&e), "rules-not-known");
    assert_eq!(store.stamp(), before, "nothing was written");
}

#[test]
fn reading_and_the_change_for_all_programs_stay() {
    let store = Silent::default();
    let a = store.open();
    let style = key(STYLE);
    a.save(&style, Some(&choice("craft")), Target::ThisProgram)
        .unwrap();
    let known = a.get(&style).unwrap();
    store.fall_silent();
    let fresh = store.open();
    assert_eq!(fresh.get(&style).unwrap(), known);
    assert_eq!(known.from, Layer::Program);
    assert_eq!(
        codes(&Surface::own(&fresh).editable(&style, &WriteScope::Global)),
        ["yes"]
    );
    fresh
        .save(&style, Some(&choice("calm")), Target::AllPrograms)
        .unwrap();
    assert_eq!(fresh.get(&style).unwrap().from, Layer::Person);
}

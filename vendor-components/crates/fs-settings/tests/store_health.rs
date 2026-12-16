//! The health of a store and how `Settings` passes it on (moved out of `store_port.rs`).
mod support;

use fs_settings::{Health, MemoryStore, Place, Raw, Scope, SettingCode, SettingsStore};
use fs_types::coded::Coded;
use support::{name, text};

/// A memory store is healthy; the contract's `Health` is a plain value.
#[test]
fn health_of_memory_is_ok() {
    assert_eq!(MemoryStore::new().health(), Health::Ok);
}

/// A3: a program that holds only `Settings` is told when its store serves only the defaults.
#[test]
fn a3_settings_problems_carry_the_health_codes() {
    use std::sync::Arc;
    struct Broken(MemoryStore);
    impl SettingsStore for Broken {
        fn stamp(&self) -> fs_settings::Stamp {
            self.0.stamp()
        }
        fn health(&self) -> Health {
            Health::Defaults(vec![
                Coded::new(SettingCode::StoreBroken)
                    .with_text("file", "settings.db")
                    .with_text("cause", "header"),
            ])
        }
        fn program_rules(&self) -> fs_settings::ProgramRules {
            self.0.program_rules()
        }
        fn known_rules(&self) -> fs_settings::KnownRules {
            self.0.known_rules()
        }
        fn instance(&self) -> fs_settings::Instance {
            self.0.instance()
        }
        fn profile(&self, s: &Scope, p: Place, id: u64) -> fs_settings::Snapshot {
            self.0.profile(s, p, id)
        }
        fn write(
            &self,
            s: &Scope,
            p: Place,
            id: u64,
            k: &fs_settings::SettingKey,
            r: Option<&Raw>,
        ) -> Result<(), Coded<SettingCode>> {
            self.0.write(s, p, id, k, r)
        }
        fn clear(&self, s: &Scope, id: u64) -> Result<(), Coded<SettingCode>> {
            self.0.clear(s, id)
        }
        fn index(&self) -> (fs_settings::ProfileSet<u64>, Vec<Coded<SettingCode>>) {
            self.0.index()
        }
        fn update_index(
            &self,
            f: &mut fs_settings::IndexFn<'_>,
        ) -> Result<fs_settings::ProfileSet<u64>, Coded<SettingCode>> {
            self.0.update_index(f)
        }
    }
    let ok = support::open("tasks", &MemoryStore::new());
    assert_eq!(ok.problems().len(), 0);
    let s = fs_settings::Settings::open(
        support::program("tasks"),
        support::catalog("tasks"),
        Arc::new(Broken(MemoryStore::new())),
        Arc::new(fs_settings::NoSystem),
    );
    s.refresh();
    let p = s.problems();
    assert_eq!(p.len(), 1);
    assert_eq!(
        (name(&p[0]), text(&p[0], "cause").as_deref()),
        ("store-broken", Some("header"))
    );
}

//! The host's own keys (`data/host-keys.toml`) of the ONE program being started. The connection the starter opens with `open()` names
//! no program, so it may read the values for all programs only; the value "for this program" is read over `manage()`, the road every
//! connection of the person already has. This is the host reading its own keys, not a proof of which program asks.
//!
//! [`OwnKeys`] is used up by one read and hands out typed values only: never a store, a `Settings` or a snapshot. It has no method
//! that writes. From `manage()` it asks for the scope of its program only and keeps of the answer only the host's keys.
//!
//! Pattern: Facade (one read in, typed values out) + Guard (a store that lives for this read and refuses every write).

use std::path::Path;
use std::sync::Arc;

use fs_settings::{
    Catalog, Coded, Health, IndexFn, Instance, KnownRules, NoSystem, Place, ProfileSet,
    ProgramName, ProgramRules, Raw, Scope, SettingCode, SettingKey, Settings, SettingsStore,
    Snapshot, Stamp,
};
use fs_settings_rpc::{ClientTimes, RpcSettingsStore};

use crate::frontend_read::stored;
use crate::look::{Layer, Locked};
use crate::look_read::{read_layers, read_lock};

const DATA: &str = include_str!("../data/host-keys.toml");

/// The prefixes of the keys the host owns.
struct HostKeys(Vec<String>);

impl HostKeys {
    /// Data that does not read owns no key: nothing of a program is read then (a test proves the shipped data).
    fn parse(text: &str) -> Self {
        let prefixes = text
            .parse::<toml::Table>()
            .ok()
            .and_then(|mut doc| doc.remove("prefixes"));
        Self(
            prefixes
                .as_ref()
                .and_then(toml::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(toml::Value::as_str)
                .filter(|p| !p.is_empty())
                .map(str::to_owned)
                .collect(),
        )
    }

    fn owns(&self, key: &SettingKey) -> bool {
        self.0.iter().any(|p| key.as_str().starts_with(p.as_str()))
    }
}

/// What one read of the settings sees: everything general from the connection of `open()`, the scope of `program` (host keys only)
/// from `own`. Nothing is written.
struct OneProgram {
    general: Arc<dyn SettingsStore>,
    own: Arc<dyn SettingsStore>,
    program: ProgramName,
    keys: HostKeys,
}

fn read_only() -> Coded<SettingCode> {
    Coded::new(SettingCode::ReadOnly).with_text("which", "host")
}

impl SettingsStore for OneProgram {
    fn stamp(&self) -> Stamp {
        self.general.stamp()
    }

    fn health(&self) -> Health {
        self.general.health()
    }

    fn instance(&self) -> Instance {
        self.general.instance()
    }

    fn program_rules(&self) -> ProgramRules {
        self.general.program_rules()
    }

    fn known_rules(&self) -> KnownRules {
        self.general.known_rules()
    }

    fn profile(&self, scope: &Scope, place: Place, profile: u64) -> Snapshot {
        match scope {
            Scope::General => self.general.profile(scope, place, profile),
            Scope::Program(p) if *p == self.program => {
                let mut values = self.own.profile(scope, place, profile).values;
                values.retain(|key, _| self.keys.owns(key));
                // the problems of this answer may name other keys of the program: none of them is kept
                Snapshot {
                    values,
                    problems: Vec::new(),
                }
            }
            Scope::Program(_) => Snapshot::default(),
        }
    }

    fn write(
        &self,
        _: &Scope,
        _: Place,
        _: u64,
        _: &SettingKey,
        _: Option<&Raw>,
    ) -> Result<(), Coded<SettingCode>> {
        Err(read_only())
    }

    fn clear(&self, _: &Scope, _: u64) -> Result<(), Coded<SettingCode>> {
        Err(read_only())
    }

    fn index(&self) -> (ProfileSet<u64>, Vec<Coded<SettingCode>>) {
        self.general.index()
    }

    fn update_index(&self, _: &mut IndexFn<'_>) -> Result<ProfileSet<u64>, Coded<SettingCode>> {
        Err(read_only())
    }
}

/// The look as the layers hold it, and why the program's own values are missing from it, when they are.
pub(crate) struct OwnLook {
    pub(crate) program: Layer,
    pub(crate) global: Layer,
    pub(crate) locked: Option<Locked>,
    /// The line to log: the program's values could not be read, the next layer holds.
    pub(crate) unread: Option<String>,
}

/// One read of the host's keys for one program. Used up by the read, so the connections end with it.
pub(crate) struct OwnKeys(OneProgram);

impl OwnKeys {
    /// `general` is the store of `open()`, `own` the one the program's scope is read from.
    fn over(
        general: Arc<dyn SettingsStore>,
        own: Arc<dyn SettingsStore>,
        program: ProgramName,
    ) -> Self {
        Self(OneProgram {
            general,
            own,
            program,
            keys: HostKeys::parse(DATA),
        })
    }

    /// Over the settings service on `socket`: `general` as `open()` made it, the program's scope over `manage()`.
    pub(crate) fn of_service(
        general: Arc<dyn SettingsStore>,
        socket: &Path,
        program: ProgramName,
    ) -> Self {
        let own = RpcSettingsStore::manage(socket, ClientTimes::default());
        Self::over(general, Arc::new(own), program)
    }

    fn open(self, catalog: Catalog) -> Settings {
        let program = self.0.program.clone();
        Settings::open(program, catalog, Arc::new(self.0), Arc::new(NoSystem))
    }

    /// The look of the program and of all programs, and the administrator's lock.
    pub(crate) fn look(self, catalog: Catalog) -> OwnLook {
        let unread = match self.0.own.health() {
            Health::Defaults(why) => why.into_iter().next().map(|why| {
                format!(
                    "fs-starter: yellow own-keys-unread program={} {}",
                    self.0.program.as_str(),
                    why.erase()
                )
            }),
            _ => None,
        };
        let settings = self.open(catalog);
        let (program, global) = read_layers(&settings);
        OwnLook {
            program,
            global,
            locked: read_lock(&settings),
            unread,
        }
    }

    /// The stored frontend choice (`fs.shell.frontend`): the program's, else the one for all programs.
    pub(crate) fn frontend(self, catalog: Catalog) -> Option<String> {
        stored(&self.open(catalog))
    }
}

#[cfg(test)]
#[path = "own_keys_tests.rs"]
mod tests;

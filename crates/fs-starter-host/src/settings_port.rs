//! The host side of the line `app.settings` (Program > Settings, Ctrl+,): fs-forms opens the settings window of the CALLING program
//! and asks here, at every open, for the program, the installed description and who answers (`owner_ask` of `settings_window.rs`).
//! Read only, nothing stored.
//!
//! The description is the ONE file the fs-starter package installs ([`SETTINGS_DESCRIPTION`]); it passes the system check before it is
//! handed on. No frontend places are named: a single file is its own root, fs-forms reads no places beside it.
//!
//! Pattern: Adapter – the port `SettingsPort` of fs-forms-run over the installed description and `AppSettings`.

use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;

use fs_forms_run::{Coded, SettingsParts, SettingsPort};
use fs_settings::SettingCode;
use fs_starter::SystemPlaces;

use crate::app_settings::AppSettings;
use crate::look_registry;
use crate::settings_window::owner_ask;
use crate::sources::StarterSources;

/// Where the package puts the description of the settings window, below the shared folder of the system level (the one that holds
/// `programs/`). Only fs-starter installs below `starter/`.
pub const SETTINGS_DESCRIPTION: &str = "starter/forms/settings/S-F1-liste.toml";

/// Pattern: Strategy – how the settings of this machine are gathered, anew at every open.
pub type Gather =
    Arc<dyn Fn() -> Result<AppSettings, fs_settings::Coded<SettingCode>> + Send + Sync>;

/// Pattern: Adapter – `SettingsPort` for the one program of a window.
pub struct InstalledSettings {
    program: String,
    description: PathBuf,
    places: SystemPlaces,
    gather: Gather,
}

impl fmt::Debug for InstalledSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InstalledSettings")
            .field("program", &self.program)
            .field("description", &self.description)
            .finish_non_exhaustive()
    }
}

impl InstalledSettings {
    /// The port of `program` over the description file `description`, which must pass `places`.
    #[must_use]
    pub fn new(
        program: impl Into<String>,
        description: impl Into<PathBuf>,
        places: SystemPlaces,
        gather: Gather,
    ) -> Self {
        Self {
            program: program.into(),
            description: description.into(),
            places,
            gather,
        }
    }

    /// The port of `program` on this machine; `None` where the system has no places.
    #[must_use]
    pub fn standard(program: &str) -> Option<Self> {
        Self::in_places(program, &SystemPlaces::standard())
    }

    /// [`Self::standard`] over the given system places.
    #[must_use]
    pub fn in_places(program: &str, places: &SystemPlaces) -> Option<Self> {
        let share = places.programs()?.parent()?.to_path_buf();
        let gathered = places.clone();
        Some(Self::new(
            program,
            share.join(SETTINGS_DESCRIPTION),
            places.clone(),
            Arc::new(move || AppSettings::in_places(&look_registry::standard(), &gathered)),
        ))
    }

    /// The description file this port hands on.
    #[must_use]
    pub fn description(&self) -> &std::path::Path {
        &self.description
    }
}

impl SettingsPort for InstalledSettings {
    fn settings(&self) -> Result<SettingsParts, Coded> {
        self.places.check(&self.description).map_err(|why| {
            eprintln!(
                "fs-starter: settings: description {} refused ({why})",
                self.description.display()
            );
            Coded::new("host-notice-frontend-missing")
                .with("extends", "net.freesynergy.Settings")
                .with("frontend", "settings")
        })?;
        let settings = (self.gather)().map_err(|why| {
            eprintln!("fs-starter: settings: {why:?}");
            Coded::new("host-notice-window-failed").with("cause", "settings-catalog")
        })?;
        let ask = owner_ask(Arc::new(settings), Some(&self.program));
        Ok(SettingsParts::new(
            self.program.clone(),
            self.description.clone(),
            Arc::new(ask),
        ))
    }
}

/// LOCKED: the one switch for Program > Settings. `false` because the UI library draws a second window without its styles (black).
/// Re-enable by setting `true` (and turn `the_host_offers_no_settings_port` in `tests/settings_port.rs` around).
const OFFERED: bool = false;

/// `sources` with the line `app.settings` answered for the window of `program`; without a program name, or while not [`OFFERED`],
/// the line stays locked.
#[must_use]
pub fn bind(sources: StarterSources, program: Option<&str>) -> StarterSources {
    match program
        .filter(|_| OFFERED)
        .and_then(|p| InstalledSettings::in_places(p, sources.modules().places()))
    {
        Some(port) => sources.with_settings_port(port),
        None => sources,
    }
}

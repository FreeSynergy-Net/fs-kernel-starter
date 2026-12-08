//! Who may change settings for everything: the programs the Scaffold names in `catalog/settings-writers.toml`, and only as the
//! checked system folder of their package, never by a name a description gives itself (review W-3 F1).
//!
//! Pattern: Specification ("is this description an installed writer?") over data.

use std::path::Path;

use fs_settings::ProgramName;
use fs_starter::SystemPlaces;

const DATA: &str = include_str!("../../catalog/settings-writers.toml");

/// The named programs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SettingsWriters(Vec<ProgramName>);

impl SettingsWriters {
    /// The list the Scaffold ships. A file that does not read names nobody (fail closed).
    pub(super) fn shipped() -> Self {
        Self::read(DATA)
    }

    fn read(text: &str) -> Self {
        let table: Option<toml::Table> = text.parse().ok();
        let names = table
            .as_ref()
            .and_then(|t| t.get("programs")?.as_array())
            .into_iter()
            .flatten()
            .filter_map(|v| ProgramName::new(v.as_str()?).ok())
            .collect();
        Self(names)
    }

    /// Whether `description` is the checked system folder of one of them.
    pub(super) fn installed_at(&self, description: &Path, places: &SystemPlaces) -> bool {
        let Some(programs) = places.programs() else {
            return false;
        };
        self.0.iter().any(|name| {
            description == programs.join(name.as_str()) && places.program_dir(name.as_str()).is_ok()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::SettingsWriters;
    use fs_settings::ProgramName;

    #[test]
    fn the_shipped_list_names_the_settings_program_and_nobody_else() {
        let shipped = SettingsWriters::shipped();
        let names: Vec<&str> = shipped.0.iter().map(ProgramName::as_str).collect();
        assert_eq!(names, [crate::settings_window::SETTINGS_PROGRAM]);
        assert_eq!(
            SettingsWriters::read("programs = 3"),
            SettingsWriters::default()
        );
    }
}

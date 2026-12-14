//! Who may change settings for everything: the programs the Scaffold names in `catalog/settings-writers.toml`, and only as an
//! INSTALLED identity (`identity.rs`), never a name a description gives itself (review W-3 F1; review G-3 D2-b, D2-d).
//! [`SettingsWriters::grants`] is the ONE rule.
//!
//! Pattern: Specification ("is this identity a settings writer?") over data.

use fs_settings::ProgramName;

use crate::identity::Identity;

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

    /// Whether `identity` is the installed folder of one of them. The folder must carry the short name itself (D2-c: one name, one
    /// package), so a folder `fs-settings` beside `settings` is no writer.
    pub(super) fn grants(&self, identity: &Identity) -> bool {
        identity
            .installed()
            .is_some_and(|folder| self.0.iter().any(|n| n.as_str() == folder))
    }
}

#[cfg(test)]
mod tests {
    use super::SettingsWriters;
    use crate::identity::Identity;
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

    #[test]
    fn only_an_installed_identity_with_the_short_name_is_a_writer() {
        let shipped = SettingsWriters::shipped();
        let name = || "settings".to_owned();
        assert!(shipped.grants(&Identity::Installed(name())));
        for no in [
            Identity::Installed("fs-settings".to_owned()),
            Identity::Installed("tasks".to_owned()),
            Identity::Local(name()),
            Identity::Borrowed(name()),
            Identity::Nameless,
        ] {
            assert!(!shipped.grants(&no), "{no:?}");
        }
    }
}

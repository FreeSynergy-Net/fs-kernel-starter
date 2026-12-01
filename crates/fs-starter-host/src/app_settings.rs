//! The host's answer to the command `app.settings` (E1): the gathered settings catalog as DATA (`SettingsView`), nothing drawn,
//! nothing stored. The form `settings` (Forms, E2) draws it.
//!
//! The files it gathers: the scaffold's own `fs.*` declarations (embedded, `fs_starter::SETTINGS_TOML`) plus every installed package file
//! `<root>/<name>/catalog/settings.toml` of the modules and programs (`CatalogPlace`, read only: a missing file is nothing, nothing is made up;
//! a file that does not read or names a foreign owner is LEFT OUT and listed in [`AppSettings::skipped`], it never blanks the whole page).
//! Every file is filled (`CatalogFile::fill`) BEFORE it is answered, so the lists of `enum-from` entries (theme, icon set ...) stand.
//!
//! Library note: this module uses `fs-settings` 0.1.4 from the registry under the name `fs_settings_answer`; the git-pinned `fs_settings`
//! of the rest of the host stays until fs-rpc 0.2 / fs-forms move (see Cargo.toml). Its types are never mixed.
//!
//! Pattern: Command Handler (`app.settings` -> `SettingsAnswer`) over Strategy (`ChoiceSource`, the registry of this machine is handed in).

use std::fs;
use std::path::Path;

use fs_components_styles::theme_registry::ThemeRegistry;
use fs_settings_answer::{
    CatalogFile, CatalogPlace, ChoiceSource, Coded, Owner, OwnerKind, SETTINGS_COMMAND,
    SettingCode, SettingsAnswer, SettingsView,
};

use crate::look_registry::ResourceChoices;

/// The registry as the source of the choices of THIS copy of fs-settings (the same one list as `ResourceChoices` gives the git copy).
struct Names<'a>(&'a dyn ThemeRegistry);

impl ChoiceSource for Names<'_> {
    fn choices(&self, from: &str) -> Option<Vec<String>> {
        <ResourceChoices as fs_settings::ChoiceSource>::choices(&ResourceChoices(self.0), from)
    }
}

/// A package file that was left out, with the reason (`catalog-invalid` with `file` and `cause`).
pub type Skipped = (String, Coded<SettingCode>);

/// The handler of `app.settings`.
#[derive(Debug, Default)]
pub struct AppSettings {
    answer: SettingsAnswer,
    skipped: Vec<Skipped>,
}

impl AppSettings {
    /// The scaffold's file plus the installed files under the standard roots of `CatalogPlace` (modules, programs).
    ///
    /// # Errors
    /// `catalog-invalid` of the scaffold's own file (never; a test proves it) or `catalog-clash` / `default-invalid` of the gather.
    pub fn standard(registry: &dyn ThemeRegistry) -> Result<Self, Coded<SettingCode>> {
        let roots = [OwnerKind::Module, OwnerKind::Program]
            .map(|k| (k, CatalogPlace::of(k).root().to_owned()));
        Self::gather(
            registry,
            &roots.each_ref().map(|(k, r)| (*k, Path::new(r.as_str()))),
        )
    }

    /// The scaffold's file plus the package files found under `roots` (`(kind, folder holding one folder per package)`).
    ///
    /// # Errors
    /// As [`AppSettings::standard`].
    pub fn gather(
        registry: &dyn ThemeRegistry,
        roots: &[(OwnerKind, &Path)],
    ) -> Result<Self, Coded<SettingCode>> {
        let names = Names(registry);
        let mut files = vec![
            CatalogFile::parse(fs_starter::SETTINGS_TOML, fs_starter::SETTINGS_FILE)?
                .fill(&names)?,
        ];
        let mut skipped = Vec::new();
        for (kind, root) in roots {
            for (label, found) in installed(*kind, root, &names) {
                match found {
                    Ok(f) => files.push(f),
                    Err(why) => skipped.push((label, why)),
                }
            }
        }
        let refs: Vec<&CatalogFile> = files.iter().collect();
        Ok(Self {
            answer: SettingsAnswer::from_files(&refs)?,
            skipped,
        })
    }

    /// The package files left out, each with its reason (empty when all read).
    #[must_use]
    pub fn skipped(&self) -> &[Skipped] {
        &self.skipped
    }

    /// Answers `command` with the optional `key` (a declared setting or a group id; see `SettingsAnswer::answer`). `None`: not the command of this
    /// handler (`app.settings`), so the next handler may ask.
    #[must_use]
    pub fn answer(&self, command: &str, key: Option<&str>) -> Option<SettingsView> {
        (command == SETTINGS_COMMAND).then(|| self.answer.answer(key))
    }
}

/// The package files of the folders under `root` (one folder per package; no folder, no file: nothing). The label is `<kind>/<folder>`.
fn installed(
    kind: OwnerKind,
    root: &Path,
    names: &dyn ChoiceSource,
) -> Vec<(String, Result<CatalogFile, Coded<SettingCode>>)> {
    let Ok(dir) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut folders: Vec<_> = dir.flatten().filter(|e| e.path().is_dir()).collect();
    folders.sort_by_key(fs::DirEntry::file_name);
    folders
        .into_iter()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let text = fs::read_to_string(e.path().join(CatalogPlace::FILE)).ok()?;
            let label = format!("{}/{name}", kind.prefix());
            Some((label.clone(), one(kind, &name, &text, &label, names)))
        })
        .collect()
}

/// One package file: parsed, owned by its folder's package only, filled.
fn one(
    kind: OwnerKind,
    name: &str,
    text: &str,
    label: &str,
    names: &dyn ChoiceSource,
) -> Result<CatalogFile, Coded<SettingCode>> {
    let owner = Owner::new(kind, name)?;
    let file = CatalogFile::parse(text, label)?;
    if !file.owned_by(&owner) {
        return Err(Coded::new(SettingCode::CatalogInvalid)
            .with_text("file", label)
            .with_text("cause", "owner"));
    }
    file.fill(names)
}

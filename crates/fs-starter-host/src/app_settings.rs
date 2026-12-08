//! The host's answer to the command `app.settings` (E1): the gathered settings catalog as DATA (`SettingsView`), nothing drawn,
//! nothing stored. The form `settings` (Forms, E2) draws it.
//!
//! The files it gathers: the scaffold's own `fs.*` declarations (embedded, `fs_starter::SETTINGS_TOML`) plus every installed package file
//! `<root>/<name>/catalog/settings.toml` of the modules and programs (`CatalogPlace`, read only: a missing file is nothing, nothing is made up;
//! a file that does not read or names a foreign owner is LEFT OUT and listed in [`AppSettings::skipped`], it never blanks the whole page).
//! Every file is filled (`CatalogFile::fill`) BEFORE it is answered, so the lists of `enum-from` entries (theme, icon set ...) stand.
//!
//! Library note: `fs-settings` is the one copy of the host (git rev of fs-components, the registry name is patched onto it in the workspace `Cargo.toml`).
//!
//! Pattern: Command Handler (`app.settings` -> `SettingsAnswer`) over Strategy (`ChoiceSource`, the registry of this machine is handed in).

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use fs_components_styles::theme_registry::ThemeRegistry;
use fs_forms_run::OwnerFilter;
use fs_settings::{
    CatalogFile, CatalogPlace, ChoiceSource, Coded, Owner, OwnerKind, SETTINGS_COMMAND,
    SettingCode, SettingsAnswer, SettingsView,
};

use crate::look_registry::ResourceChoices;

/// A package file that was left out, with the reason (`catalog-invalid` with `file` and `cause`).
pub type Skipped = (String, Coded<SettingCode>);

/// The handler of `app.settings`.
#[derive(Debug, Default)]
pub struct AppSettings {
    answer: SettingsAnswer,
    skipped: Vec<Skipped>,
}

impl AppSettings {
    /// The scaffold's file plus the installed files of the system places: the folders `fs_starter::system_modules_dir()` and `programs_dir()`
    /// (the same two the host uses everywhere, Windows anchor included), every file through `SystemPlaces::standard()` (no link, owned by
    /// the system, not writable by others); a file that does not pass is left out and listed in [`AppSettings::skipped`].
    ///
    /// No caller yet: the form `settings` (E2) wires it; `pub` so that the form reaches it.
    ///
    /// # Errors
    /// `catalog-invalid` of the scaffold's own file (never; a test proves it) or `default-invalid` of the gather.
    pub fn standard(registry: &dyn ThemeRegistry) -> Result<Self, Coded<SettingCode>> {
        Self::in_places(registry, &fs_starter::SystemPlaces::standard())
    }

    /// [`AppSettings::standard`] over the given system places.
    ///
    /// # Errors
    /// As [`AppSettings::standard`].
    pub fn in_places(
        registry: &dyn ThemeRegistry,
        places: &fs_starter::SystemPlaces,
    ) -> Result<Self, Coded<SettingCode>> {
        let modules = places.modules();
        let programs = places.programs();
        let roots: Vec<(OwnerKind, &Path)> = [
            (OwnerKind::Module, modules.as_deref()),
            (OwnerKind::Program, programs.as_deref()),
        ]
        .into_iter()
        .filter_map(|(k, r)| r.map(|r| (k, r)))
        .collect();
        Self::gather(registry, places, &roots)
    }

    /// The scaffold's file plus the package files found under `roots` (`(kind, folder holding one folder per package)`); each file must
    /// pass `places` (`SystemPlaces::check`).
    ///
    /// # Errors
    /// As [`AppSettings::standard`].
    pub fn gather(
        registry: &dyn ThemeRegistry,
        places: &fs_starter::SystemPlaces,
        roots: &[(OwnerKind, &Path)],
    ) -> Result<Self, Coded<SettingCode>> {
        let names = ResourceChoices(registry);
        let mut files = vec![
            CatalogFile::parse(fs_starter::SETTINGS_TOML, fs_starter::SETTINGS_FILE)?
                .fill(&names)?,
        ];
        let mut skipped = Vec::new();
        for (kind, root) in roots {
            for (label, found) in installed(*kind, root, places, &names) {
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

    /// [`AppSettings::answer`] for ONE owner (`Some`: only the keys under `program.<name>.` / `module.<name>.`; `None`: all owners). A window of
    /// a program asks with its owner, never with `None` (review A2); `None` is for fs-settings, which shows everything.
    #[must_use]
    pub fn answer_for(
        &self,
        owner: Option<&Owner>,
        command: &str,
        key: Option<&str>,
    ) -> Option<SettingsView> {
        (command == SETTINGS_COMMAND).then(|| self.answer.answer_for(owner, key))
    }

    /// Answers `command` with the optional `key` (a declared setting or a group id; see `SettingsAnswer::answer`). `None`: not the command of this
    /// handler (`app.settings`), so the next handler may ask.
    #[must_use]
    pub fn answer(&self, command: &str, key: Option<&str>) -> Option<SettingsView> {
        (command == SETTINGS_COMMAND).then(|| self.answer.answer(key))
    }
}

/// The port `SettingsAsk` of `fs-forms-run` answered by the host: `app.settings` of ONE owner (a program window) or, only without an
/// owner (fs-settings itself), of all.
///
/// Pattern: Adapter (`SettingsAsk` of fs-forms-run over `AppSettings::answer_for`).
#[derive(Debug, Clone)]
pub struct OwnerAsk {
    settings: Arc<AppSettings>,
    served: Served,
}

/// Whose settings an [`OwnerAsk`] serves: closed unless said otherwise (A6).
#[derive(Debug, Clone)]
enum Served {
    All,
    Owner(Owner),
    /// No owner is known (fail-closed): nothing is served.
    Nobody,
}

impl OwnerAsk {
    /// The window of the program `name`: only `program.<name>.*`.
    ///
    /// # Errors
    /// `owner-invalid` of `Owner::new` (a name that is no program name).
    pub fn program(settings: Arc<AppSettings>, name: &str) -> Result<Self, Coded<SettingCode>> {
        Ok(Self {
            settings,
            served: Served::Owner(Owner::new(OwnerKind::Program, name)?),
        })
    }

    /// fs-settings itself (the caller has recognised it, never "no program"): every owner.
    #[must_use]
    pub fn all(settings: Arc<AppSettings>) -> Self {
        Self {
            settings,
            served: Served::All,
        }
    }

    /// No known owner (fail-closed, review A6): the list is empty, never the list of all.
    #[must_use]
    pub fn nobody(settings: Arc<AppSettings>) -> Self {
        Self {
            settings,
            served: Served::Nobody,
        }
    }

    /// The filter of the list that goes with this ask (the same rule as the answer).
    #[must_use]
    pub fn filter(&self) -> OwnerFilter {
        match &self.served {
            Served::All => OwnerFilter::All,
            Served::Owner(o) => OwnerFilter::Owner(o.clone()),
            Served::Nobody => OwnerFilter::Many(Vec::new()),
        }
    }
}

impl fs_forms_run::SettingsAsk for OwnerAsk {
    fn ask(&self) -> SettingsView {
        let owner = match &self.served {
            Served::Nobody => return SettingsView::default(),
            Served::All => None,
            Served::Owner(o) => Some(o),
        };
        self.settings
            .answer_for(owner, SETTINGS_COMMAND, None)
            .unwrap_or_default()
    }
}

/// The package files of the folders under `root` (one folder per package; no folder, no file: nothing). The label is `<kind>/<folder>`.
/// Only a file or folder that is NOT THERE is silent; one that does not pass `places` or does not read is listed with its cause.
fn installed(
    kind: OwnerKind,
    root: &Path,
    places: &fs_starter::SystemPlaces,
    names: &dyn ChoiceSource,
) -> Vec<(String, Result<CatalogFile, Coded<SettingCode>>)> {
    let dir = match fs::read_dir(root) {
        Ok(dir) => dir,
        // no folder, no packages; a folder that cannot be read is listed (label `<kind>/`), it is not silence
        Err(why) if matches!(why.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            return Vec::new();
        }
        Err(_) => {
            let label = format!("{}/", kind.prefix());
            let cause = Coded::new(SettingCode::CatalogInvalid)
                .with_text("file", label.as_str())
                .with_text("cause", "read");
            return vec![(label, Err(cause))];
        }
    };
    let mut folders: Vec<_> = dir.flatten().collect();
    folders.sort_by_key(fs::DirEntry::file_name);
    folders
        .into_iter()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let file = e.path().join(CatalogPlace::FILE);
            // a folder without the file (or a file that is no folder) is nothing; a link is a file that is there and is refused below
            if matches!(fs::symlink_metadata(&file), Err(why) if why.kind() == ErrorKind::NotFound || why.kind() == ErrorKind::NotADirectory)
            {
                return None;
            }
            let label = format!("{}/{name}", kind.prefix());
            let refused = |cause: String| {
                Err(Coded::new(SettingCode::CatalogInvalid)
                    .with_text("file", label.as_str())
                    .with_text("cause", cause))
            };
            let found = match places.check(&file) {
                Err(why) => refused(why.to_string()),
                Ok(()) => match fs::read_to_string(&file) {
                    Ok(text) => one(kind, &name, &text, &label, names),
                    Err(_) => refused("read".to_owned()),
                },
            };
            Some((label.clone(), found))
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

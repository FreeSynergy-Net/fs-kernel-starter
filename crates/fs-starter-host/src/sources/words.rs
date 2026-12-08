//! The words a module brings: `manifest.mf2m` + `<tag>.<hash>.mf2b`, packed by `fs-blueprint package module`, from
//! `<module>/catalog/texts/` or compiled into the program, loaded by `Mf2Texts::from_files`. The window asks them after its own
//! words (`ctx.say`: the chain is made by fs-forms-run).
//!
//! Pattern: Port adapter + Factory Method (`ModuleWords::in_locale` makes the words of a language from the files of the package).

use std::path::Path;
use std::sync::Arc;

use fs_components_mf2::{DateData, Mf2Texts, NoDates, PackageDir, PackageFiles};
use fs_components_words::{Args, Locale, Said, TextId, Words};
use fs_forms_run::ModuleWords;

/// Strategy: the files of one texts package that may be asked from any thread.
pub trait TextFiles: PackageFiles + Send + Sync {}

impl<T: PackageFiles + Send + Sync> TextFiles for T {}

/// The packed texts of one module and the date data its sentences are formatted with.
pub struct PackedWords {
    files: Arc<dyn TextFiles>,
    dates: Arc<dyn DateData>,
}

impl std::fmt::Debug for PackedWords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PackedWords").finish_non_exhaustive()
    }
}

/// No sentence at all: every key is missing, so the next in the chain answers (the window then shows the bare word id, e.g. `person.emails`).
struct Silent;

impl Words for Silent {
    fn say(&self, id: &TextId, _: &Args) -> Said {
        Said::missing(id)
    }
}

/// The texts in `<folder>/catalog/texts/`; `None` where there are none.
pub(super) fn in_folder(folder: &Path) -> Option<Arc<dyn TextFiles>> {
    let dir = folder.join("catalog").join("texts");
    dir.is_dir()
        .then(|| Arc::new(PackageDir::new(dir)) as Arc<dyn TextFiles>)
}

/// Whether the package loads (English is tried: the language every package must have).
///
/// # Errors
/// What `Mf2Texts::from_files` says (manifest or catalog unreadable, no language).
pub(super) fn check_files(files: &dyn TextFiles) -> Result<bool, String> {
    Mf2Texts::from_files(files, &Locale::english(), &NoDates)
        .map(|_| true)
        .map_err(|e| format!("{e:?}"))
}

impl PackedWords {
    /// The words of the module in `folder`, or `None` when it has none or they cannot be loaded (said on stderr; `--check-system` says it
    /// as `no-module-texts` / `module-texts-broken`). Without words a head is the bare word id of the type catalog. Dates stay neutral
    /// (`NoDates`): the date tables are language packages, not part of a module.
    #[must_use]
    pub fn of(folder: &Path, module: &str) -> Option<Arc<dyn ModuleWords>> {
        Self::from_files(in_folder(folder)?, Arc::new(NoDates), module)
    }

    /// As [`Self::of`], for a package from any place.
    pub(super) fn from_files(
        files: Arc<dyn TextFiles>,
        dates: Arc<dyn DateData>,
        module: &str,
    ) -> Option<Arc<dyn ModuleWords>> {
        match check_files(files.as_ref()) {
            Ok(_) => Some(Arc::new(Self { files, dates })),
            Err(e) => {
                eprintln!("fs-starter: module-texts-broken module={module} why={e}");
                None
            }
        }
    }
}

impl ModuleWords for PackedWords {
    fn in_locale(&self, locale: &Locale) -> Arc<dyn Words> {
        match Mf2Texts::from_files(self.files.as_ref(), locale, self.dates.as_ref()) {
            Ok(texts) => Arc::new(texts),
            Err(_) => Arc::new(Silent),
        }
    }
}

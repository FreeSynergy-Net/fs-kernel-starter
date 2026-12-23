//! The help text of a command that is a NAME of a text object (`"text": "workflow.help.get"`): resolved in `en` and `de` from the packed texts
//! of the module itself, `<module>/catalog/texts/` (`manifest.mf2m` + `<tag>.<hash>.mf2b`, read by `Mf2Texts::from_files`). The folder and its
//! files are opened as carefully as `commands.json` is (`read::open_plain`, no symlink, regular files, at most `read::MAX_BYTES` each).
//! Every flaw (no folder, a link, a file too large, a language or a name missing) is the one cause `command-help`.
//!
//! Pattern: Strategy (`SafeFiles` is the `PackageFiles` of a checked folder) + lazy Loader (`ModuleTexts` loads the two languages once, at the first name).

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use fs_components_mf2::{LoadError, Mf2Texts, NoDates, PackageFiles};
use fs_components_words::{Locale, TextId, Words};

use super::model::{Cause, Refusal};
use super::read::{MAX_BYTES, open_plain};

fn refused() -> Refusal {
    Refusal::Unreadable(Cause::CommandHelp)
}

/// The files of one texts folder: plain files only, never a link, none over [`MAX_BYTES`].
struct SafeFiles(PathBuf);

fn plain(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && m.len() <= MAX_BYTES)
}

impl PackageFiles for SafeFiles {
    fn names(&self) -> Result<Vec<String>, LoadError> {
        let list = fs::read_dir(&self.0).map_err(|e| LoadError::Read(e.to_string()))?;
        Ok(list
            .flatten()
            .filter(|e| plain(&e.path()))
            .filter_map(|e| e.file_name().into_string().ok())
            .collect())
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, LoadError> {
        let path = self.0.join(name);
        let wrong = || LoadError::Read(format!("{name}: not a plain file of the package"));
        if name.contains(['/', '\\']) || !plain(&path) {
            return Err(wrong());
        }
        let mut bytes = Vec::new();
        open_plain(&path)
            .map_err(|_| wrong())?
            .take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| wrong())?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(wrong());
        }
        Ok(bytes)
    }
}

/// The two languages of a module's packed texts.
struct Loaded {
    en: Mf2Texts,
    de: Mf2Texts,
}

/// Does the package hold a catalog of exactly this language? (`Mf2Texts` would answer a missing `de` in English, which a help text must not.)
fn has_language(files: &SafeFiles, tag: &str) -> bool {
    let prefix = format!("{tag}.");
    files.names().is_ok_and(|names| {
        names.iter().any(|n| {
            n.strip_prefix(&prefix)
                .and_then(|r| r.strip_suffix(".mf2b"))
                .is_some_and(|hash| !hash.is_empty() && !hash.contains('.'))
        })
    })
}

fn load(catalog: &Path) -> Result<Loaded, Refusal> {
    let folder = catalog.join("texts");
    let meta = fs::symlink_metadata(&folder).map_err(|_| refused())?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(refused());
    }
    let files = SafeFiles(folder);
    let one = |tag: &str| {
        if !has_language(&files, tag) {
            return Err(refused());
        }
        let locale = Locale::parse(tag).map_err(|_| refused())?;
        Mf2Texts::from_files(&files, &locale, &NoDates).map_err(|_| refused())
    };
    Ok(Loaded {
        en: one("en")?,
        de: one("de")?,
    })
}

/// The texts of one module, loaded at the first name asked (a module with inline help never touches the folder).
pub(super) struct ModuleTexts<'a> {
    /// `<module>/catalog`; `None` for a text that came from nowhere on disk (a module compiled in).
    catalog: Option<&'a Path>,
    loaded: Option<Result<Loaded, Refusal>>,
}

impl<'a> ModuleTexts<'a> {
    pub(super) fn new(catalog: Option<&'a Path>) -> Self {
        Self {
            catalog,
            loaded: None,
        }
    }

    /// The English and the German text of the object `name`.
    pub(super) fn resolve(&mut self, name: &str) -> Result<(String, String), Refusal> {
        let catalog = self.catalog.ok_or_else(refused)?;
        let loaded = self.loaded.get_or_insert_with(|| load(catalog));
        let texts = loaded.as_ref().map_err(Clone::clone)?;
        let say = |t: &Mf2Texts| {
            let said = t.say(&TextId::new(name), &fs_components_words::Args::new());
            said.is_found()
                .then(|| said.text().to_owned())
                .ok_or_else(refused)
        };
        Ok((say(&texts.en)?, say(&texts.de)?))
    }
}

//! The folder of the bundled modules a command line names, and whether it is read BESIDE the system folder or INSTEAD of it: the
//! words `--modules DIR` (adds: the system folder is read as always) and `--only-modules DIR` (replaces: the system folder is not
//! read at all, so an old system module cannot meet the ones of DIR). `--check-system`, `--list-commands` and `me` read them here.
//!
//! Pattern: Value Object with a Parser (the two words in, one folder choice out; nothing else of the host spells the flag names).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fs_starter::Exit;

/// The word that adds a folder of bundled modules next to the system folder.
pub(crate) const FLAG_ADD: &str = "--modules";
/// The word that takes a folder of modules INSTEAD of the system folder.
pub(crate) const FLAG_ONLY: &str = "--only-modules";

/// The sentences of `texts/` (`--modules`: beside the installed ones, `--only-modules`: instead of them).
const NOTICE_ADDED: &str = "host-notice-modules-added";
const NOTICE_ONLY: &str = "host-notice-modules-only";

/// The folder the person named and what happens to the system folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ModulesDir {
    dir: PathBuf,
    replaces_system: bool,
}

/// The two places a read of modules has: the bundled folder and the system folder (`None`: nothing is read there).
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Folders {
    pub(crate) bundled: PathBuf,
    pub(crate) system: Option<PathBuf>,
}

impl ModulesDir {
    /// `--modules DIR`: the folder next to the system folder.
    pub(crate) fn adding(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            replaces_system: false,
        }
    }

    /// `--only-modules DIR`: the folder instead of the system folder.
    pub(crate) fn replacing(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            replaces_system: true,
        }
    }

    /// The choice `flag dir` says, or `None` when `flag` is neither of the two words.
    pub(crate) fn of(flag: &str, dir: impl Into<PathBuf>) -> Option<Self> {
        match flag {
            FLAG_ADD => Some(Self::adding(dir)),
            FLAG_ONLY => Some(Self::replacing(dir)),
            _ => None,
        }
    }

    /// Whether `flag` is one of the two words.
    pub(crate) fn is_word(flag: &str) -> bool {
        flag == FLAG_ADD || flag == FLAG_ONLY
    }

    /// The words of a window start without the folder choice, and the choice itself (`None`: no word). The two words are taken out
    /// where they stand, with the value after each; like `--new-instance` this is a known edge for a path that is spelled like a word.
    ///
    /// # Errors
    /// A word without a value, or a second choice (the same word twice, or both words): one folder choice only, as on the other commands.
    pub(crate) fn strip(args: &[String]) -> Result<(Vec<String>, Option<Self>), String> {
        let mut rest = Vec::with_capacity(args.len());
        let mut chosen: Option<Self> = None;
        let mut it = args.iter();
        while let Some(word) = it.next() {
            if !Self::is_word(word) {
                rest.push(word.clone());
                continue;
            }
            let dir = it.next().ok_or_else(|| format!("{word} needs a value"))?;
            if chosen.is_some() {
                return Err(format!(
                    "{FLAG_ADD} and {FLAG_ONLY} are said once, one of them"
                ));
            }
            chosen = Self::of(word, dir);
        }
        Ok((rest, chosen))
    }

    /// The line every window start with a folder says, never silent: where the modules come from, and whether the installed ones are left out.
    pub(crate) fn notice(&self) -> String {
        let id = if self.replaces_system {
            NOTICE_ONLY
        } else {
            NOTICE_ADDED
        };
        crate::sources::outdated_words::naming_dir(
            id,
            &self.dir().to_string_lossy(),
            &fs_forms_run::session_locale(),
        )
    }

    /// The named folder, made absolute (the word of the person is meant from where they stand).
    pub(crate) fn dir(&self) -> PathBuf {
        std::path::absolute(&self.dir).unwrap_or_else(|_| self.dir.clone())
    }

    /// The folders to read: the named one as the bundled folder, and the system folder `system` unless this choice replaces it.
    pub(crate) fn folders(&self, system: Option<&Path>) -> Folders {
        Folders {
            bundled: self.dir(),
            system: if self.replaces_system {
                None
            } else {
                system.map(Path::to_path_buf)
            },
        }
    }
}

/// The words without the folder of modules, and the folder; wrong words end the start with the code of wrong words.
pub(crate) fn take_folder(args: &[String]) -> Result<(Vec<String>, Option<ModulesDir>), ExitCode> {
    ModulesDir::strip(args).map_err(|why| {
        eprintln!("fs-starter: {why}\nTry `fs-starter --help`.");
        ExitCode::from(Exit::USAGE.code())
    })
}

/// Say [`ModulesDir::notice`] when the start has a folder (never silent).
pub(crate) fn say_notice(folder: Option<&ModulesDir>) {
    if let Some(named) = folder {
        eprintln!("{}", named.notice());
    }
}

/// The line when the folder of modules is named for anything but a window with real data.
const MODULES_REFUSED: &str = "modules-dir-window-only: --modules / --only-modules go with a window start (--description or --program) without --sample-data; sample data attaches no module";

/// The folder of modules was named for a command that has no window with real data: said, exit `Exit::USAGE`.
pub(crate) fn refused() -> ExitCode {
    eprintln!("fs-starter: {MODULES_REFUSED}\nTry `fs-starter --help`.");
    ExitCode::from(Exit::USAGE.code())
}

/// Whether the command may carry a folder of modules: a window that is not `--sample-data`.
pub(crate) fn takes_modules(command: &fs_forms_run::Command) -> bool {
    matches!(command, fs_forms_run::Command::Window(c) if !c.sample_data)
}

#[cfg(test)]
#[path = "modules_dir_tests.rs"]
mod tests;

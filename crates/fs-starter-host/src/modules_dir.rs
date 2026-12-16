//! The folder of the bundled modules a command line names, and whether it is read BESIDE the system folder or INSTEAD of it: the
//! words `--modules DIR` (adds: the system folder is read as always) and `--only-modules DIR` (replaces: the system folder is not
//! read at all, so an old system module cannot meet the ones of DIR). `--check-system`, `--list-commands` and `me` read them here.
//!
//! Pattern: Value Object with a Parser (the two words in, one folder choice out; nothing else of the host spells the flag names).

use std::path::{Path, PathBuf};

/// The word that adds a folder of bundled modules next to the system folder.
pub(crate) const FLAG_ADD: &str = "--modules";
/// The word that takes a folder of modules INSTEAD of the system folder.
pub(crate) const FLAG_ONLY: &str = "--only-modules";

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

#[cfg(test)]
#[path = "modules_dir_tests.rs"]
mod tests;

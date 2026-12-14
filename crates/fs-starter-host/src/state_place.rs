//! The state folder of the person: the ONE place where the starter keeps what is neither data nor setting of the person but what the
//! host leaves behind (the update mark, the log of every module service).
//!
//! Pattern: Value object (a checked folder, the one derivation of it) – extracted from `update/marker.rs` so the mark and the logs
//! share one answer to "where is the state folder", and no module or host code reads `XDG_STATE_HOME` on its own.

use std::path::{Path, PathBuf};

/// `<state>/freesynergy`; `state` is `$XDG_STATE_HOME`, else `%LOCALAPPDATA%`, else `~/.local/state`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatePlace {
    folder: PathBuf,
}

impl StatePlace {
    /// The place of this person; `None` without any of the variables (no fallback below `/tmp`).
    #[must_use]
    pub fn standard() -> Option<Self> {
        let env = |k: &str| {
            std::env::var_os(k)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        let base = env("XDG_STATE_HOME")
            .or_else(|| env("LOCALAPPDATA"))
            .or_else(|| env("HOME").map(|h| h.join(".local/state")))?;
        Some(Self::in_folder(&base.join("freesynergy")))
    }

    /// A given folder (tests).
    #[must_use]
    pub fn in_folder(folder: &Path) -> Self {
        Self {
            folder: folder.to_path_buf(),
        }
    }

    /// The state folder itself.
    #[must_use]
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The folder of the logs of the module services: `<state>/freesynergy/logs` (made private by whoever writes into it).
    #[must_use]
    pub fn log_folder(&self) -> PathBuf {
        self.folder.join("logs")
    }
}

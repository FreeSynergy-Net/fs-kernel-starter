//! The real ports of the frontend switch: the new window is a process of this very program file started with an ARRAY of words (no
//! shell), the choice is kept through the registered settings, and the old window is left to the window host (see [`LeavesOld`]).
//!
//! Pattern: Adapter (each port of `frontend_switch.rs` over a process, the settings and the window host).

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use fs_forms_run::{Coded, FrontendRef, SWITCH_FAILED};
use fs_settings::ProgramName;

use crate::frontend_switch::{ChoiceKeeper, NewWindow, OldWindow, Started};
use crate::registered::SettingsStart;

/// How long a new window may take to stay up before it counts as ready: a process that ended inside this time did not come up. Only
/// a default; [`ProcessWindows::with_grace`] changes it. (A real "window is shown" signal comes with the window host; until then the
/// process still running after this time is the proof.)
pub const READY_GRACE: Duration = Duration::from_millis(1500);

/// The word that names the frontend: one word, the id after the `=`, so an id is never read as a flag of its own.
pub const FRONTEND_WORD: &str = "--frontend=";

/// Starts `<this program file> <words> --frontend=<id> --new-instance` as a process; the words are an array.
#[derive(Clone, Debug)]
pub struct ProcessWindows {
    exe: PathBuf,
    words: Vec<OsString>,
    grace: Duration,
}

impl ProcessWindows {
    /// The windows of the program file `exe` with the `words` of the running window (without its own frontend word).
    #[must_use]
    pub fn new(exe: PathBuf, words: &[String]) -> Self {
        let mut kept: Vec<OsString> = Vec::with_capacity(words.len());
        let mut skip = false;
        for word in words {
            if skip {
                skip = false;
            } else if word == "--frontend" {
                skip = true;
            } else if !word.starts_with(FRONTEND_WORD) && word != crate::slots::FLAG {
                kept.push(word.into());
            }
        }
        Self {
            exe,
            words: kept,
            grace: READY_GRACE,
        }
    }

    /// The same windows with another time to come up.
    #[must_use]
    pub fn with_grace(mut self, grace: Duration) -> Self {
        self.grace = grace;
        self
    }
}

impl NewWindow for ProcessWindows {
    fn open(&self, frontend: &FrontendRef) -> Result<Box<dyn Started>, Coded> {
        let mut word = OsString::from(FRONTEND_WORD);
        word.push(frontend.as_str());
        let child = Command::new(&self.exe)
            .args(&self.words)
            .arg(word)
            .arg(crate::slots::FLAG)
            .stdin(Stdio::null())
            .spawn()
            .map_err(|e| {
                Coded::new(SWITCH_FAILED)
                    .with("id", frontend.as_str())
                    .with("kind", format!("{:?}", e.kind()))
            })?;
        Ok(Box::new(Running {
            child: Some(child),
            grace: self.grace,
        }))
    }
}

/// A started process: ready when it is still there after the grace time. Whatever happens to this object, the process is handed to the
/// [`Reaper`] at the end, so it never stays a zombie (the new window lives on by its own; this process only waits for its end).
struct Running {
    child: Option<Child>,
    grace: Duration,
}

impl Started for Running {
    fn ready(&mut self) -> bool {
        let end = Instant::now() + self.grace;
        loop {
            let Some(child) = self.child.as_mut() else {
                return false;
            };
            match child.try_wait() {
                Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(20)),
                Ok(None) => return true,
                // ended (any code) or not askable: it did not come up
                _ => return false,
            }
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(child) = self.child.take() {
            Reaper::hand_over(child);
        }
    }
}

/// Pattern: Active Object (small) - waits for the end of a child in a thread of its own, so the child is reaped when it ends and the
/// click that started it never waits for it. The thread ends with the child; nothing else is kept.
pub struct Reaper;

impl Reaper {
    /// Hands `child` over: its end is waited for and its code dropped.
    pub fn hand_over(mut child: Child) {
        // a thread that cannot be made leaves the child to be reaped when this process ends (the same as before this object)
        let _ = std::thread::Builder::new()
            .name("window-reaper".to_owned())
            .spawn(move || {
                let _ = child.wait();
            });
    }
}

/// The old window is left open: the window host has no word to close its own window yet (the window ends when the person closes it).
/// The switch asks `close` only after the new window is up, so nothing is ever lost; closing for the person is the open card at the
/// window host (`fs-forms-run`).
#[derive(Clone, Copy, Debug, Default)]
pub struct LeavesOld;

impl OldWindow for LeavesOld {
    fn close(&self) {}
}

/// Keeps the choice through the registered settings of the build (`SettingsStart::keep_frontend`: the settings write path).
pub struct RegisteredKeeper {
    settings: Arc<dyn SettingsStart>,
    program: ProgramName,
    installed: Vec<String>,
}

impl RegisteredKeeper {
    /// The keeper for `program`, which installed the frontends `installed` (the readable ids of its choice).
    #[must_use]
    pub fn new(
        settings: Arc<dyn SettingsStart>,
        program: ProgramName,
        installed: Vec<String>,
    ) -> Self {
        Self {
            settings,
            program,
            installed,
        }
    }
}

impl ChoiceKeeper for RegisteredKeeper {
    fn keep(&self, frontend: &FrontendRef) -> Result<(), Coded> {
        self.settings
            .keep_frontend(&self.program, &self.installed, frontend.as_str())
    }
}

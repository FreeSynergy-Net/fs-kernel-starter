//! The switch of the frontend of a running window: the starter's answer to the port `OpenWith` of `fs-forms-run` (the line "other
//! frontend" of the program menu). It looks the frontend up in the KNOWN list of the program first (an id that is not there, or a
//! different program, is refused and nothing is started), opens the new window with `--frontend=<id>` (one word, the id never read as
//! a flag; the words are an array, never a shell string), and closes the old window ONLY after the new one is ready. If the new one
//! does not come up the old window stays and the answer is `SWITCH_FAILED`. The choice is kept as the person's preference for this
//! program (the settings write path, never a file) once the new window is up.
//!
//! Pattern: Command handler (the port `OpenWith` implemented over four small ports: the new window, the old window, the kept choice
//! and the check of readiness) - the order of the steps is this object's, how each is done is the port's.

use std::fmt;

use fs_forms_run::{
    Coded, FRONTEND_UNKNOWN, FrontendRef, OpenWith, PROGRAM_OTHER, ProgramRef, SWITCH_FAILED,
};

/// Pattern: Command port - starts another window of the program with a frontend; `Err` when nothing could be started.
pub trait NewWindow: Send + Sync {
    /// Starts the window; it is not yet ready.
    ///
    /// # Errors
    /// The code `SWITCH_FAILED` when the process could not be started.
    fn open(&self, frontend: &FrontendRef) -> Result<Box<dyn Started>, Coded>;
}

/// Pattern: State - a window that was started: whether it came up.
pub trait Started {
    /// Waits until the window is up (`true`) or has ended / did not come up in time (`false`).
    fn ready(&mut self) -> bool;
}

/// Pattern: Command port - ends the window that asked for the switch.
pub trait OldWindow: Send + Sync {
    /// Closes the old window. Called only after the new one is ready.
    fn close(&self);
}

/// Pattern: Command port - keeps the person's choice of frontend for the program (the settings write path).
pub trait ChoiceKeeper: Send + Sync {
    /// Keeps `frontend` as the choice for the program of this window.
    ///
    /// # Errors
    /// The code `SWITCH_FAILED` (with its cause) when the choice could not be kept.
    fn keep(&self, frontend: &FrontendRef) -> Result<(), Coded>;
}

/// The ports a switch is made of.
pub struct SwitchParts {
    /// Starts the new window.
    pub windows: Box<dyn NewWindow>,
    /// Closes the old window after the new one is ready.
    pub old: Box<dyn OldWindow>,
    /// Keeps the choice.
    pub keeper: Box<dyn ChoiceKeeper>,
}

/// The switch of one window: of `program`, whose frontends are `known`.
pub struct FrontendSwitch {
    program: ProgramRef,
    known: Vec<FrontendRef>,
    parts: SwitchParts,
}

impl FrontendSwitch {
    /// The switch of the window of `program`, which has the frontends `known` (the ids of its package).
    #[must_use]
    pub fn new(program: ProgramRef, known: Vec<FrontendRef>, parts: SwitchParts) -> Self {
        Self {
            program,
            known,
            parts,
        }
    }
}

impl fmt::Debug for FrontendSwitch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FrontendSwitch")
            .field("program", &self.program)
            .field("known", &self.known)
            .finish_non_exhaustive()
    }
}

impl OpenWith for FrontendSwitch {
    fn open_with(&self, program: &ProgramRef, frontend: &FrontendRef) -> Result<(), Coded> {
        // before anything is started: the program is this one, and the frontend is one of its own
        if *program != self.program {
            return Err(Coded::new(PROGRAM_OTHER).with("program", program.as_str()));
        }
        if !self.known.contains(frontend) {
            return Err(Coded::new(FRONTEND_UNKNOWN).with("id", frontend.as_str()));
        }
        let mut started = self.parts.windows.open(frontend)?;
        if !started.ready() {
            // the new window did not come up: the old one stays, the choice is not kept
            return Err(Coded::new(SWITCH_FAILED).with("id", frontend.as_str()));
        }
        // the new window is up: a choice that cannot be kept leaves both windows (nothing is closed on a failure)
        self.parts.keeper.keep(frontend)?;
        self.parts.old.close();
        Ok(())
    }
}

#[cfg(test)]
#[path = "frontend_switch_tests.rs"]
mod tests;

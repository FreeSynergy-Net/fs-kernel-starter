//! Whether a start may ask for the first start of the person, and what it does instead. The ONE object that decides: no other file
//! of the host looks at `--picture`, `--steps`, `--sample-data` or the seat for this.
//!
//! A one-time run that only draws or checks (picture, steps, sample data) never touches the person. A seat that is not the person's
//! (an AI or bot seat, a run) never asks: it only reports that the person is not set up yet. A host that names no seat does nothing.
//!
//! Pattern: Specification (one question, "what does this run do about `me`", answered in one place; the `match`es are over closed
//! sets and stand only here).

use fs_forms_run::Config;

/// Who sits at this start. A BUILD fact: the composition root of a binary names it (today `Seat::Person`, so `Bot` and `Run` never
/// occur in production, whoever starts the starter). The starter cannot tell who started it (person card C-1, V1 gate); a composition
/// for an agent, MCP or workflow run must name `Bot` or `Run`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Seat {
    /// The build names no seat: the first start does nothing (the default of tests and of a host that has no person).
    #[default]
    Unnamed,
    /// The person at their own screen (their own OS user, started by them).
    Person,
    /// An AI or bot seat: it never makes `me`.
    Bot,
    /// A run (an automatic start): it never makes `me`.
    Run,
}

/// What kind of start this is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Run {
    /// The window of a program; the flags say that it is not a window of the person (a picture, a played steps file, sample data).
    Window {
        /// `--picture`: the window is drawn to a file.
        picture: bool,
        /// `--steps`: input is played on it.
        steps: bool,
        /// `--sample-data`: test data held in this process.
        sample_data: bool,
    },
    /// `--check-system`.
    CheckSystem,
    /// `fs-starter me`.
    MeCommand,
}

impl Run {
    /// The window the words of `c` ask for.
    #[must_use]
    pub fn window(c: &Config) -> Self {
        Self::Window {
            picture: c.picture.is_some(),
            steps: c.steps.is_some(),
            sample_data: c.sample_data,
        }
    }
}

/// What a start does about `me`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// Nothing: `me` is not looked at.
    Nothing,
    /// Look at `me` and say it if it is not there; never ask.
    Report,
    /// Look at `me`; if it is not there, ask the person once.
    Ask,
}

/// The one decision.
#[derive(Clone, Copy, Debug, Default)]
pub struct FirstStartRule;

impl FirstStartRule {
    /// What `seat` does about `me` in `run`.
    #[must_use]
    pub fn decide(seat: Seat, run: Run) -> Move {
        let sees = match seat {
            Seat::Unnamed => return Move::Nothing,
            Seat::Person => true,
            Seat::Bot | Seat::Run => false,
        };
        match run {
            Run::Window {
                picture: false,
                steps: false,
                sample_data: false,
            }
            | Run::MeCommand => {
                if sees {
                    Move::Ask
                } else {
                    Move::Report
                }
            }
            Run::Window { .. } => Move::Nothing,
            Run::CheckSystem => Move::Report,
        }
    }
}

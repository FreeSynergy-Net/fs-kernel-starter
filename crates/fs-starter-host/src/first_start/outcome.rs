//! What a first start did, as the lines it says (`ok|yellow|red code key=value`) and the exit code of `fs-starter me`.
//!
//! Pattern: Value Object (the result of one step; it renders itself, nobody looks inside to decide).

use fs_forms_run::Coded;
use fs_starter::Exit;

use super::door::Born;
use super::names::code;
use super::waiting::Started;
use crate::sources::line;

/// The end of one first-start step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The rule said nothing is done.
    Skipped,
    /// The module person is not installed.
    NoModule,
    /// `me` is there.
    Present,
    /// `me` is not there and this seat does not ask: reported only.
    NotSetUp,
    /// `me` was made and the waiting modules were started.
    Born(Born, Vec<Started>),
    /// The window of the form `me` is open; the person decides there (the observer of the window tells the rest later).
    Opened,
    /// The person confirmed the form `me` in the window (the window made `me`) and the waiting modules were started.
    Confirmed(Vec<Started>),
    /// `me` is not there and the person could not be asked (pending window, no terminal, a no, no answer).
    Unasked(Coded),
    /// The call was refused or failed: the modules stay waiting.
    Failed(Coded),
    /// The service of person could not be reached or read.
    Unreachable(Coded),
}

impl Outcome {
    /// Nothing worth a line in a window start.
    #[must_use]
    pub fn is_quiet(&self) -> bool {
        matches!(
            self,
            Self::Skipped | Self::NoModule | Self::Present | Self::Opened
        )
    }

    /// The lines, one finding each.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        match self {
            Self::Skipped | Self::NoModule | Self::Opened => Vec::new(),
            Self::Present => vec![format!("ok {}", code::PRESENT)],
            Self::NotSetUp => vec![format!(
                "yellow {} word={}",
                code::NOT_SET_UP,
                super::names::word::NOT_SET_UP
            )],
            Self::Born(born, started) => {
                let mut out = vec![format!("ok {} record={}", code::BORN, born.0)];
                out.extend(started.iter().map(started_line));
                out
            }
            Self::Confirmed(started) => {
                let mut out = vec![format!("ok {}", code::CONFIRMED)];
                out.extend(started.iter().map(started_line));
                out
            }
            Self::Unasked(c) => vec![format!("yellow {}", line(c))],
            Self::Failed(c) => vec![format!("red {} {}", code::FAILED, line(c))],
            Self::Unreachable(c) => vec![format!("yellow {} {}", code::UNREACHABLE, line(c))],
        }
    }

    /// The exit code of `fs-starter me`: done when `me` is there (or nothing is to do), failed when it is not.
    #[must_use]
    pub fn exit(&self) -> Exit {
        match self {
            Self::Skipped
            | Self::NoModule
            | Self::Present
            | Self::Opened
            | Self::Born(..)
            | Self::Confirmed(_) => Exit::DONE,
            Self::NotSetUp | Self::Unasked(_) | Self::Failed(_) | Self::Unreachable(_) => {
                Exit::FAILED
            }
        }
    }
}

fn started_line(s: &Started) -> String {
    match &s.up {
        Ok(()) => format!("ok {} module={}", code::WAITING_UP, s.module),
        Err(c) => format!(
            "yellow {} module={} {}",
            code::WAITING_DOWN,
            s.module,
            line(c)
        ),
    }
}

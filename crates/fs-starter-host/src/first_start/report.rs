//! Where an outcome that arrives LATER is said: the window of the form `me` tells its end after the step returned, so the step
//! cannot print it itself. A port: the real one writes the lines on stderr, the tests keep them.
//!
//! Pattern: Port (the observer of the window tells "what happened", never how it is shown).

use super::outcome::Outcome;

/// Says an [`Outcome`] to the person.
pub trait Report: Send + Sync {
    /// Say `outcome` (nothing for a quiet one).
    fn report(&self, outcome: &Outcome);
}

/// The lines on stderr, as the window start says its other findings.
#[derive(Clone, Copy, Debug, Default)]
pub struct StderrReport;

impl Report for StderrReport {
    fn report(&self, outcome: &Outcome) {
        for line in outcome.lines() {
            eprintln!("fs-starter: {line}");
        }
    }
}

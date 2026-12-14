//! What the window of the form `me` tells when it ends: `Confirmed` starts the waiting modules in the same run (once), `Cancelled`
//! starts nothing and keeps the pending line (the person is asked again at the next window start only), `Refused` says its code and
//! starts nothing. This object never confirms anything: the confirm is the person's press in the window.
//!
//! Pattern: Observer (told by the window owner exactly once; a second call is ignored, so the modules are never started twice).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fs_forms_run::{Coded, FormOutcome, Outcome as WindowEnd, WindowId};

use super::names::code;
use super::outcome::Outcome;
use super::report::Report;
use super::waiting::Waiting;

/// The observer of one `me` window.
pub struct MeOutcome {
    waiting: Arc<dyn Waiting + Send + Sync>,
    report: Arc<dyn Report>,
    told: AtomicBool,
}

impl MeOutcome {
    /// An observer that starts `waiting` after a confirm and says its findings through `report`.
    #[must_use]
    pub fn new(waiting: Arc<dyn Waiting + Send + Sync>, report: Arc<dyn Report>) -> Self {
        Self {
            waiting,
            report,
            told: AtomicBool::new(false),
        }
    }

    /// What the end of the window means for the first start.
    fn meaning(&self, end: WindowEnd) -> Outcome {
        match end {
            WindowEnd::Confirmed => Outcome::Confirmed(self.waiting.start()),
            WindowEnd::Cancelled => Outcome::Unasked(pending()),
            WindowEnd::Refused(code) => Outcome::Failed(code),
            // an outcome of a later forms version: nothing is started on a word this host does not know
            _ => Outcome::Unasked(Coded::new(code::WINDOW_UNKNOWN)),
        }
    }
}

/// The coded notice of a question that stays open.
pub(super) fn pending() -> Coded {
    Coded::new(code::PENDING).with("command", super::names::ME_COMMAND)
}

impl FormOutcome for MeOutcome {
    fn done(&self, _: &WindowId, end: WindowEnd) {
        if self.told.swap(true, Ordering::SeqCst) {
            return;
        }
        self.report.report(&self.meaning(end));
    }
}

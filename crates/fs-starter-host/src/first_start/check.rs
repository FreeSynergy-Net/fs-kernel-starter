//! `--check-system` and the person that is not set up: ONE red line ("person not set up yet -> first start") instead of a
//! `module-down` for every module that waits for `me`.
//!
//! Pattern: Value Object (what the check saw about `me`; it hides the noise and says the one line).

use fs_forms_run::Coded;

use super::door::{Anchor, PersonDoor};
use super::names::{code, word};
use super::rule::{FirstStartRule, Move, Run, Seat};
use super::service_door::ServiceDoor;
use crate::check_report::{Report, Verdict};
use crate::sources::StarterSources;

/// The code and cause of a module service that did not come up: what a module that waits for `me` ends with (`owner-no-me`).
const START_FAILED_CODE: &str = "host-notice-data-unreachable";
const START_FAILED_CAUSE: &str = "start";

/// What the check found about `me`.
#[derive(Debug, Default)]
pub(crate) struct MeCheck {
    missing: bool,
    hidden: Vec<String>,
}

impl MeCheck {
    /// Look at `me` (only if the rule lets this seat look; a service that cannot be read is left to the lines of the modules).
    pub(crate) fn read(seat: Seat, sources: &StarterSources) -> Self {
        Self::of(seat, &ServiceDoor(sources))
    }

    /// [`Self::read`] over any door.
    pub(crate) fn of(seat: Seat, door: &dyn PersonDoor) -> Self {
        let looks = FirstStartRule::decide(seat, Run::CheckSystem) != Move::Nothing;
        Self {
            missing: looks && matches!(door.anchor(), Ok(Anchor::Missing)),
            hidden: Vec::new(),
        }
    }

    /// Whether the failure `code` of `module` is the noise of the missing `me` and so is not said (the one line names the module). Only
    /// a module that did not start (`host-notice-data-unreachable`, cause `start`: it ends by itself with `owner-no-me` after its wait)
    /// is that noise; every other failure of every module stays a red line of its own.
    pub(crate) fn hides(&mut self, module: &str, code: &Coded) -> bool {
        let waits = self.missing
            && module != super::names::PERSON_MODULE
            && code.code == START_FAILED_CODE
            && code
                .params
                .contains(&("cause".to_owned(), START_FAILED_CAUSE.to_owned()));
        if waits {
            self.hidden.push(module.to_owned());
        }
        waits
    }

    /// The one red line, if `me` is missing.
    pub(crate) fn say(&self, r: &mut Report) {
        if self.missing {
            r.say(
                Verdict::Red,
                &format!(
                    "{} word={} command=\"fs-starter me\" waiting={}",
                    code::NOT_SET_UP,
                    word::NOT_SET_UP,
                    self.hidden.join(",")
                ),
            );
        }
    }
}

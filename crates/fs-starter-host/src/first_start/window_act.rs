//! The first start of a window start, at the composition root: the ONE rule and the look at `me` decide; when the person is to be
//! asked, the first act (the form `me` of person) is handed to the run of forms, which shows it BEFORE the program window. Every
//! other answer is said as a line and the run goes on without a first act.
//!
//! Pattern: Factory (hands out a `FirstAct` or nothing; the rule stays in `rule.rs`, the sequencing in forms).

use std::sync::Arc;

use fs_forms_run::{Config, FirstAct};

use super::door::PersonDoor;
use super::me_act::me_act;
use super::names::PERSON_MODULE;
use super::outcome::Outcome;
use super::report::{Report, StderrReport};
use super::rule::{Run, Seat};
use super::service_door::ServiceDoor;
use super::step::{FirstStep, Gate};
use super::waiting::{ServiceWaiting, Waiting};
use super::window_outcome::MeOutcome;
use crate::sources::StarterSources;

/// The first act of this window start, or `None` (said on stderr when there is something to say; never an error of the window).
pub(crate) fn first_act(seat: Seat, sources: &Arc<StarterSources>, c: &Config) -> Option<FirstAct> {
    let waiting: Arc<dyn Waiting + Send + Sync> = Arc::new(ServiceWaiting(Arc::clone(sources)));
    let said: Arc<dyn Report> = Arc::new(StderrReport);
    let door = ServiceDoor(sources);
    act_over(seat, Run::window(c), &door, &waiting, &said, || {
        person_records(sources, |line| eprintln!("fs-starter: {line}"))
    })
}

/// The records the first act draws from: the module person by its NAME, the need derived from what is installed (a bare name is
/// not a need: `connect_saying("person")` was refused as `cause=range` and no first act was ever built).
pub(super) fn person_records(
    sources: &StarterSources,
    say: impl Fn(String) + Send + 'static,
) -> Result<Arc<dyn fs_forms_run::Records>, fs_forms_run::Coded> {
    sources.connect_module_saying(PERSON_MODULE, say)
}

/// The same over ports (the tests give fakes): `records` is read only when the person is to be asked.
pub(super) fn act_over(
    seat: Seat,
    run: Run,
    door: &dyn PersonDoor,
    waiting: &Arc<dyn Waiting + Send + Sync>,
    said: &Arc<dyn Report>,
    records: impl FnOnce() -> Result<Arc<dyn fs_forms_run::Records>, fs_forms_run::Coded>,
) -> Option<FirstAct> {
    let step = FirstStep {
        seat,
        door,
        waiting: &**waiting,
    };
    let outcome = match step.gate(run) {
        Gate::Done(outcome) => outcome,
        Gate::Ask => {
            let heard = Arc::new(MeOutcome::new(Arc::clone(waiting), Arc::clone(said)));
            match records().and_then(|r| me_act(r, heard)) {
                Ok(act) => return Some(act),
                Err(code) => Outcome::Unasked(code),
            }
        }
    };
    if !outcome.is_quiet() {
        said.report(&outcome);
    }
    None
}

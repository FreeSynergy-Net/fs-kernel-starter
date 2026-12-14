//! The first start of the person: the ONE shared step that finds the form `me` of the module person empty and, with the explicit
//! consent of the person, makes `me` through the door (`me.create`). The words of the shape (module, form, command, arguments, word
//! ids) are named once in [`names`]; the decision whether to ask at all is one object ([`rule`]); the rest are ports with a fake in
//! the tests (the door, the question, the waiting modules).
//!
//! Not here: autostart in the person binary, a placeholder `me`, the match with Kanidm, rights, the waiting kit of the modules.
//!
//! Pattern: Facade (this file only declares modules and re-exports what the host uses).

mod ask;
mod birth;
mod check;
mod door;
mod me_command;
pub(crate) mod names;
mod outcome;
mod report;
mod rule;
mod service_door;
mod step;
mod tty;
mod waiting;
mod window_form;
mod window_outcome;
mod words;

#[cfg(test)]
mod fakes;
#[cfg(test)]
mod rule_tests;
#[cfg(test)]
mod step_tests;
#[cfg(test)]
mod tty_tests;
#[cfg(test)]
mod window_tests;

pub use report::{Report, StderrReport};
pub use rule::Seat;
pub use waiting::{Started, Waiting};
pub use window_form::MeWindow;
pub use window_outcome::MeOutcome;

pub(crate) use check::MeCheck;
pub(crate) use me_command::run as run_me_command;
pub(crate) use step::window_step;

#[cfg(test)]
mod check_tests;

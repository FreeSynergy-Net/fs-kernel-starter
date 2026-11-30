//! The parts of a hold of a module service that a window needs for its module AND for the services its module requires: the waits, the spec
//! (the same program file and expectation as the read, border 3, on the socket of the module, border 4), the lines the hold says, and the hold
//! without a session ([`hold_plain`]). Split from `held.rs` (the records of the window) to keep both small.
//!
//! Pattern: Facade over `fs_rpc::hold` (spec + observer in one place).

use fs_forms_run::Coded;
use fs_rpc::{Hold, HoldEvent, HoldSpec, ReconnectTimes, hold};

use super::answer::Limits;
use super::known::Known;
use super::service::{UNREACHABLE, cause, parts, socket_of};

/// The waits of the hold: the whole budget of a read (`limits.time`) is the ceiling, so the window never waits longer for the hold than
/// it waits for the read (the defaults of fs-rpc would block it 30 s + 10 s when no module answers).
pub(super) fn times(limits: &Limits) -> ReconnectTimes {
    ReconnectTimes {
        attempt: limits.time / 4,
        give_up: limits.time / 2,
        ..ReconnectTimes::default()
    }
}

/// The line one event says on stderr; `None` for an event this host does not know yet (the enum grows).
#[must_use]
pub(super) fn event_line(module: &str, event: &HoldEvent) -> Option<String> {
    let what = match event {
        HoldEvent::Attached {
            resync_needed: false,
            ..
        } => "attached",
        HoldEvent::Attached {
            resync_needed: true,
            ..
        } => "attached resync",
        HoldEvent::GaveUp { error } => {
            return Some(format!(
                "fs-starter: hold module={module} gave-up error={}",
                error.code().as_str()
            ));
        }
        HoldEvent::Detached => "detached",
        _ => return None,
    };
    Some(format!("fs-starter: hold module={module} {what}"))
}

/// The spec of a hold of `known`: the same program file and expectation as the read (`parts`, border 3), on its socket (border 4).
pub(super) fn spec_of(known: &Known, limits: &Limits) -> Result<HoldSpec, Coded> {
    let (_, expected, starter) = parts(known)?;
    Ok(HoldSpec::new(
        &known.name,
        socket_of(&known.name)?,
        expected,
        Box::new(starter),
    )
    .with_times(times(limits)))
}

/// The observer that gives each line of the hold of `known` to `say`.
pub(super) fn observer_of(
    known: &Known,
    say: impl Fn(String) + Send + 'static,
) -> impl Fn(HoldEvent) + Send + 'static {
    let module = known.name.clone();
    move |event: HoldEvent| {
        if let Some(line) = event_line(&module, &event) {
            say(line);
        }
    }
}

/// Hold the service of `known` without a session (the services a window needs besides its module); starts it if none runs.
///
/// # Errors
/// The codes of `parts` and `socket_of`; `host-notice-data-unreachable` (cause `hold`) when no connection stands in time.
pub(super) fn hold_plain(
    known: &Known,
    limits: &Limits,
    say: impl Fn(String) + Send + 'static,
) -> Result<Hold, Coded> {
    hold(spec_of(known, limits)?, observer_of(known, say))
        .map_err(|_| cause(UNREACHABLE, &known.name, "hold"))
}

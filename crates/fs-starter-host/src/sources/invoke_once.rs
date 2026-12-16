//! One `invokeIf` call over a connection WITHOUT a held session (a service of level 1 that still serves the precondition): the write
//! carries the `expect` the dialog pinned, so the module's compare-and-set decides; nothing goes to a history (there is none). A fresh
//! run key makes the step unique, so the call is never taken for the repeat of another.
//!
//! Pattern: Command (the same job as the session's, `session::if_job`) with a throw-away step; Deviation: no history, no watch.

use std::io;

use fs_forms_run::{Coded, RevisionToken};

use super::answer::Limits;

/// The service has no `invokeIf` (a level-1 service that does not serve it): the precondition cannot be sent. Fail closed: NEVER a fallback to the
/// plain `invoke` without it (that would lose the compare-and-set).
pub(super) const EXPECT_UNSUPPORTED: &str = "host-notice-invoke-expect-unsupported";
use super::invoke::Written;
use super::part::Part;
use super::run_key::RunKey;
use super::service::{UNREACHABLE, cause};
use super::session::{if_job, refusal_of};

/// `invokeIf` of `key` on `record` with the precondition `expect`, over the handle of the part.
///
/// # Errors
/// The refusal as a code; `form-source-conflict` (with `by-program`, `by-person`) when someone else changed the record; `host-notice-data-unreachable`.
pub(super) fn call(
    part: &Part,
    module: &str,
    key: &str,
    record: &str,
    args: &[(String, String)],
    expect: &RevisionToken,
    limits: &Limits,
) -> Result<Written, Coded> {
    let run = RunKey::new(module);
    let job = if_job(
        key,
        record,
        args,
        Some(expect),
        run.as_str().to_owned(),
        "1".into(),
    );
    // the part of a call without a window is not open yet: it is opened like for every other write
    let reply = part
        .write_once(job, limits.time)?
        .map_err(|e: io::Error| lacking(module, &e))?;
    if reply.failed {
        return Err(refusal_of(module, &reply, "form-source-conflict"));
    }
    Ok(Written {
        record: reply.record,
        text: reply.text,
    })
}

/// What a failed call means: an `unimplemented` of the service is "cannot carry the precondition", anything else is "unreachable".
fn lacking(module: &str, e: &io::Error) -> Coded {
    let missing = e
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<capnp::Error>())
        .is_some_and(|c| c.kind == capnp::ErrorKind::Unimplemented);
    if missing {
        cause(EXPECT_UNSUPPORTED, module, "invoke")
    } else {
        cause(UNREACHABLE, module, "invoke").with("io", e.kind().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unimplemented_invoke_if_is_unsupported_never_a_fallback_and_other_failures_stay_unreachable()
     {
        let none = io::Error::other(capnp::Error::unimplemented("invokeIf".into()));
        assert_eq!(lacking("person", &none).code, EXPECT_UNSUPPORTED);
        let broken = io::Error::other(capnp::Error::failed("gone".into()));
        assert_eq!(lacking("person", &broken).code, UNREACHABLE);
        assert_eq!(
            lacking("person", &io::ErrorKind::TimedOut.into()).code,
            UNREACHABLE
        );
    }
}

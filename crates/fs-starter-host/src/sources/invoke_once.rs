//! One `invokeIf` call over a connection WITHOUT a held session (a service of level 1 that still serves the precondition): the write
//! carries the `expect` the dialog pinned, so the module's compare-and-set decides; nothing goes to a history (there is none). A fresh
//! run key makes the step unique, so the call is never taken for the repeat of another.
//!
//! Pattern: Command (the same job as the session's, `session::if_job`) with a throw-away step; Deviation: no history, no watch.

use std::io;

use fs_forms_run::{Coded, RevisionToken};

use super::answer::Limits;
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
    let reply = part.call(job, limits.time).map_err(|e: io::Error| {
        cause(UNREACHABLE, module, "invoke").with("io", e.kind().to_string())
    })?;
    if reply.failed {
        return Err(refusal_of(module, &reply, "form-source-conflict"));
    }
    Ok(Written {
        record: reply.record,
        text: reply.text,
    })
}

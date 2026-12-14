//! The scope rules of the fake module and its read log (what a test asks: which form was read in which scope).
//!
//! Pattern: Specification (the scope a module refuses) + Log (one line per `page`: `form scope`, in the file `FAKE_READ_LOG` if set).

use std::io::Write;

use fs_rpc::Problem;

/// With `FAKE_REFUSE=<form>=<kind>:<status>:<detail>` that form is refused with that kind (`form-source-<kind>`), as a module that has
/// nothing yet (`not-ready` 503) or does not allow the read (`forbidden` 403) does.
///
/// # Errors
/// The problem `form-source-<kind>` when `FAKE_REFUSE` names this form.
pub fn refuse_kind(form: &str) -> Result<(), capnp::Error> {
    let want = std::env::var("FAKE_REFUSE").unwrap_or_default();
    let Some((f, rest)) = want.split_once('=') else {
        return Ok(());
    };
    let mut parts = rest.splitn(3, ':');
    let (Some(kind), Some(status), Some(detail)) = (parts.next(), parts.next(), parts.next())
    else {
        return Ok(());
    };
    if f != form {
        return Ok(());
    }
    let status = status.parse().unwrap_or(500);
    Err(Problem::new(format!("form-source-{kind}"), kind, detail, status).into_error())
}

/// Log the read; refuse the scope like a module does: a one-record form needs a record id (404), the scope `gone` is a record that
/// was deleted (404), and with `FAKE_ONLY_SCOPE=<form>=<scope>` that form is served in that scope only (404).
///
/// # Errors
/// The problem `form-source-unknown-scope`.
pub fn refuse_scope(form: &str, scope: &str, single: bool) -> Result<(), capnp::Error> {
    if let Some(path) = std::env::var_os("FAKE_READ_LOG") {
        // a failed write of the log only makes the test that reads it fail
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            let _ = writeln!(file, "{form} {scope}");
        }
    }
    refuse_kind(form)?;
    let only = std::env::var("FAKE_ONLY_SCOPE").unwrap_or_default();
    let other = only
        .split_once('=')
        .is_some_and(|(f, s)| f == form && s != scope);
    if (single && scope.is_empty()) || scope == "gone" || other {
        let said = "the scope is no record of this module";
        return Err(
            Problem::new("form-source-unknown-scope", "unknown-scope", said, 404).into_error(),
        );
    }
    Ok(())
}

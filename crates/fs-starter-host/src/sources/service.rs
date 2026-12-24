//! Talking to the module service: find the program in the module folder, make sure ONE service runs (`ensure_single`, the version
//! handshake of fs-rpc, the heartbeat) for the way `process`; and the read as a job on the handle of the part: say hello (`FormSource`
//! level), read the pages of every form the module declares. The socket is the one `default_socket(<module>)` gives in the runtime folder of this person, nothing else (border 4).
//! Everything the service answers is foreign data: [`super::answer`] holds the borders.
//!
//! Pattern: Facade over fs-rpc (`ensure_single`) + Command (the read job) + Adapter (records by field of the module in, rows by channel out).

use std::path::{Path, PathBuf};

use super::entries::Wire;
use fs_forms_run::{Coded, FormRecords};
use fs_kernel_interfaces::forms::FORM_SOURCE_MIN_LEVEL;
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::{Expected, Job, ServerStarter, SingleTimes, ensure_single, stop_server};

use super::answer::{Limits, clean};
use super::catalog::ModuleCatalog;
use super::declared;
use super::fetched::Fetched;
use super::known::Known;
use super::level::{self, Levels};
use super::pages::read_pages;
use super::part::Part;
use crate::registered::ServiceCheck;
use crate::service_log::LoggedStarter;

pub(super) const UNREACHABLE: &str = "host-notice-data-unreachable";
const CONTRACT: &str = "host-notice-data-contract";
pub(super) const ANSWER: &str = "host-notice-data-answer";

/// The refusal of a module that listens but does not answer its first question yet: the one answer a cold first start may still turn
/// into records. Every other refusal is final.
pub(super) fn is_not_ready_yet(code: &Coded) -> bool {
    code.code == UNREACHABLE
        && code
            .params
            .iter()
            .any(|(k, v)| k == "cause" && v == "hello")
}

pub(super) fn cause(code: &str, module: &str, why: &str) -> Coded {
    Coded::new(code).with("module", module).with("cause", why)
}

/// The socket of the module: only `default_socket(<module>)`, never a path from a description, a word or the service.
pub(super) fn socket_of(module: &str) -> Result<PathBuf, Coded> {
    fs_rpc::default_socket(module).ok_or_else(|| Coded::new("host-notice-data-no-socket"))
}

/// The starter that notes that THIS call started the service (a service that was up already is not ours to end).
struct Noted<'a> {
    inner: LoggedStarter,
    started: &'a std::cell::Cell<bool>,
}

impl ServerStarter for Noted<'_> {
    fn start(&self) -> std::io::Result<()> {
        self.started.set(true);
        self.inner.start()
    }
}

/// The program file of the module service (border 3: only the program file of the module folder, any version).
pub(super) fn exe_of(known: &Known) -> Result<PathBuf, Coded> {
    known
        .service()
        .map_err(|why| cause(UNREACHABLE, &known.name, why))
}

/// How the service of a module is started and what it must say about itself: the ONE place (border 3: only the program file of the
/// module folder; any version, the contract version was compared with the catalog of the module by the host, border 2, here only the
/// protocol). `up` and the hold of the window both take it from here. What the service prints goes to its log file
/// (`service_log`, the size limit is `limits.log_bytes`).
pub(super) fn parts(
    known: &Known,
    limits: &Limits,
) -> Result<(PathBuf, Expected, LoggedStarter), Coded> {
    let exe = exe_of(known)?;
    let starter = LoggedStarter::new(
        &exe,
        known.start_args(),
        &known.name,
        &known.version.to_string(),
        limits.log_bytes,
    );
    Ok((exe, Expected::new(""), starter))
}

/// A service that is up (started from the folder of the module if none runs; `ours` is set when THIS call started it) and the
/// capability of `FormSource` on it. What `check` says goes first (a service left over from a replaced package is ended, never used).
pub(super) async fn up(
    known: &Known,
    socket: &Path,
    limits: &Limits,
    ours: &std::cell::Cell<bool>,
    check: &dyn ServiceCheck,
) -> Result<fs_rpc::Single<form_source::Client>, Coded> {
    let (exe, expected, inner) = parts(known, limits)?;
    // half of the budget for the end of an old service, the rest for the start of the installed one
    check.renew(known, &exe, socket, limits.time / 2).await?;
    let starter = Noted {
        inner,
        started: ours,
    };
    // a new service gets `limits.start` to listen (data); the whole call is that plus the budget of a call
    let mut times = SingleTimes {
        overall: limits.up_ceiling(),
        ..SingleTimes::default()
    };
    times.handshake.start = limits.start;
    ensure_single::<form_source::Client>(socket, &expected, &starter, &times, Some(&exe))
        .await
        .map_err(|_| cause(UNREACHABLE, &known.name, "start"))
}

/// The heartbeat is a duty of every module service (ADR 0104): a service that does not answer it is not trusted with the window. The same
/// road on every system (Unix socket or Windows pipe, chosen inside `fs-rpc`); a system with neither says `heartbeat-unsupported`, never a silent `Ok`.
/// The name of the beat channel depends on the rpc family of the module: see [`super::beat_facet`].
pub(super) async fn beat(known: &Known, socket: &Path) -> Result<fs_rpc::Pulse, Coded> {
    super::beat_facet::beat_of(&known.name, &known.version, socket).await
}

/// The cause word of a failed heartbeat: only a system without any road says `heartbeat-unsupported`.
pub(super) fn beat_cause(why: &fs_rpc::BeatError) -> &'static str {
    match why {
        fs_rpc::BeatError::Unsupported => "heartbeat-unsupported",
        _ => "heartbeat",
    }
}

pub(super) fn text(t: capnp::Result<capnp::text::Reader<'_>>, max: usize) -> Result<String, ()> {
    Ok(clean(t.map_err(|_| ())?.to_str().map_err(|_| ())?, max))
}

/// A one-time command (`--picture`, `--check-system`) ends the service it started itself: the service has no other user, and the
/// deadline without a user (SB-3) is not there yet. A service that was up before is never ended.
pub(super) async fn finish(socket: &Path, started: &std::cell::Cell<bool>, end: bool) {
    if end && started.get() {
        let _ = stop_server(socket).await;
    }
}

/// Check and read over the handle of the part: the records of every declared form, as rows by channel, and the levels (what the
/// service said and what the host works with: `min(level, its own)`; a service below the minimum is refused, cause `level`, with
/// `level` and `minimum`).
///
/// # Errors
/// A code `host-notice-data-*` with the module and the cause; nothing half read is returned.
pub(super) fn fetch(
    part: &Part,
    known: &Known,
    catalog: &dyn ModuleCatalog,
    wires: &[Wire],
    limits: &Limits,
) -> Result<Fetched, Coded> {
    let Fetched {
        mut records,
        levels,
        standing,
    } = part.read(
        read_job(known.name.clone(), wires.to_vec(), *limits),
        "hello",
        limits.time,
    )?;
    // what the module says of its commands (parameters, title, access, revert): the dialogs and the question before a delete come from it
    records.declared = declared::commands_in(catalog)
        .map_err(|why| cause(CONTRACT, &known.name, "commands").with("reason", why))?;
    Ok(Fetched {
        records,
        levels,
        standing,
    })
}

fn read_job(module: String, wires: Vec<Wire>, limits: Limits) -> Job<Result<Fetched, Coded>> {
    Box::new(move |client| {
        Box::pin(async move {
            let client: form_source::Client = capnp::capability::FromClientHook::new(client.hook);
            Ok(read_from(&client, &module, &wires, &limits).await)
        })
    })
}

async fn read_from(
    client: &form_source::Client,
    module: &str,
    wires: &[Wire],
    limits: &Limits,
) -> Result<Fetched, Coded> {
    let hello = client
        .hello_request()
        .send()
        .promise
        .await
        .map_err(|_| cause(UNREACHABLE, module, "hello"))?;
    let hello = hello.get().map_err(|_| cause(ANSWER, module, "hello"))?;
    // the gate is cumulative: every level >= the minimum is taken, the host uses min(level, its own) (`level`); below it: refused with the reason
    let said = hello.get_level();
    let Some(used) = level::negotiate(said) else {
        return Err(cause(CONTRACT, module, "level")
            .with("level", said.to_string())
            .with("minimum", FORM_SOURCE_MIN_LEVEL.to_string()));
    };
    let provider =
        text(hello.get_provider(), 64).map_err(|()| cause(ANSWER, module, "provider"))?;
    let out = read_pages(client, module, wires, limits).await?;
    Ok(Fetched {
        records: FormRecords {
            provider,
            forms: out.forms,
            problems: out.problems,
            ..FormRecords::default()
        },
        levels: Levels {
            service: said,
            used,
        },
        standing: out.standing,
    })
}

pub(super) fn run<T>(
    limits: &Limits,
    known: &Known,
    work: impl std::future::Future<Output = Result<T, Coded>>,
) -> Result<T, Coded> {
    run_within(limits.time, known, work)
}

/// [`run`] with the ceiling `within` (the start of a service may take longer than a read: `Limits::up_ceiling`).
pub(super) fn run_within<T>(
    within: std::time::Duration,
    known: &Known,
    work: impl std::future::Future<Output = Result<T, Coded>>,
) -> Result<T, Coded> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| cause(UNREACHABLE, &known.name, "runtime"))?;
    let local = tokio::task::LocalSet::new();
    local
        .block_on(&runtime, async { tokio::time::timeout(within, work).await })
        .unwrap_or_else(|_| Err(cause(UNREACHABLE, &known.name, "time")))
}

#[cfg(test)]
mod tests {
    use super::beat_cause;

    #[test]
    fn an_unsupported_system_is_named_and_every_other_failure_is_a_plain_heartbeat() {
        assert_eq!(
            beat_cause(&fs_rpc::BeatError::Unsupported),
            "heartbeat-unsupported"
        );
        assert_eq!(beat_cause(&fs_rpc::BeatError::NoAnswer), "heartbeat");
        assert_eq!(beat_cause(&fs_rpc::BeatError::Refused), "heartbeat");
    }
}

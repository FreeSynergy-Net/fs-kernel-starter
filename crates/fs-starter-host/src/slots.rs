//! More windows of one program (`--new-instance`, ADR 0097 and the draft N3): the first window keeps the endpoint
//! `<name>.window`; every further window takes the first FREE of `<name>.window-2` .. `<name>.window-9`. Who is free is decided
//! by the lock of `fs_rpc::bind_socket` (through [`crate::instance::claim_free`]), never by a window.
//!
//! A start without the flag walks the places `1..=9` ([`walk`]): a free one is taken, a window of a replaced program file (a package
//! upgrade while it was open, Linux) is passed by, a process of another user refuses the start (Linux), any other window gets the
//! words. The old window is not touched.
//!
//! The name of a window for `introduce(instance)` is `<program>#<k>` ([`label`]; the first window is `#1`).
//!
//! Pattern: Strategy (the endpoint of slot `k` comes from a function) over the existing single-instance lock.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fs_forms_run::session_locale;
use fs_starter::{Exit, ProgramName};

use crate::instance::{self, Check, Guard, InstanceTimes};
use crate::sources::outdated_words::said;

/// The word of the host that asks for a new window next to the running ones.
pub const FLAG: &str = "--new-instance";
/// The code when no place is left (`2..=9` taken; without the flag: `1..=9` all held by windows of a replaced file).
pub const FULL: &str = "instance-slots-full";
/// The code when a process of another user listens on a place of this program's window.
const FOREIGN: &str = "instance-foreign-user";
/// The sentences of the host about windows (`texts/`).
const HANDED: &str = "host-notice-window-handed-over";
const REPLACED: &str = "host-notice-window-replaced";
const REFUSED: &str = "host-notice-window-refused";
/// The code (and the sentence) when a start with a folder of modules would be handed to a window that is already open.
pub const RUNNING_WINDOW: &str = "modules-dir-running-window";
const RUNNING_WINDOW_TEXT: &str = "host-notice-modules-running-window";
/// The first and the last place a further window can take.
const FIRST: u8 = 2;
const LAST: u8 = 9;

/// The words without `--new-instance`, and whether it was there (the flag is a word of the host, not of `fs-forms-run`).
/// It is taken out wherever it stands, also as the value of another word (`--description --new-instance`) and before
/// `--check-system`: a known edge, accepted (such a path is no program name).
#[must_use]
pub fn strip(args: &[String]) -> (Vec<String>, bool) {
    let words: Vec<String> = args.iter().filter(|a| *a != FLAG).cloned().collect();
    let found = words.len() != args.len();
    (words, found)
}

/// The name a window says in `introduce`: `<program>#<k>`.
#[must_use]
pub fn label(program: &str, k: u8) -> String {
    format!("{program}#{k}")
}

/// The endpoint of the further window `k` of the program: `default_socket("<name>.window-<k>")`. `None` without `XDG_RUNTIME_DIR`.
#[must_use]
pub fn endpoint_of(program: &ProgramName, k: u8) -> Option<PathBuf> {
    fs_rpc::default_socket(&format!("{program}.window-{k}"))
}

/// Take the smallest free place `2..=9`: `Some((k, guard))`, or `None` when there is no endpoint (no `XDG_RUNTIME_DIR`: the
/// program starts without the rule, like the first window does).
///
/// # Errors
/// `instance-slots-full` when `2..=9` are all taken, else the codes of [`instance::claim_free`].
pub fn claim_next(
    endpoint_of: &dyn Fn(u8) -> Option<PathBuf>,
    check: Check,
) -> Result<Option<(u8, Guard)>, String> {
    for k in FIRST..=LAST {
        let Some(path) = endpoint_of(k) else {
            return Ok(None);
        };
        if let Some(guard) = instance::claim_free(&path, check)? {
            return Ok(Some((k, guard)));
        }
    }
    Err(FULL.to_owned())
}

/// What a start finds at a place.
///
/// Pattern: Value Object (what [`walk`] decides over).
#[derive(Debug)]
// only Linux looks at who holds a place
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
enum Found<T> {
    /// Nobody was there: the place is taken now.
    Free(T),
    /// A window of a replaced program file holds it: never handed to.
    Replaced,
    /// Any other window holds it: it gets the words.
    Held,
    /// A process of another user listens there: nothing is handed over and the walk ends.
    Foreign,
}

/// Where the walk ends: the place `k`, taken or to hand over to.
///
/// Pattern: Value Object (the answer of [`walk`]).
#[derive(Debug, PartialEq, Eq)]
enum Step<T> {
    Take(u8, T),
    HandOver(u8),
}

/// The places `1..=9` in order, up to the first that is not held by a window of a replaced file; a process of another user ends it.
///
/// Pattern: Chain of Responsibility (each place takes the start or passes it on); `look` is the Strategy that looks at one place.
///
/// # Errors
/// [`FOREIGN`] at a place of another user, [`FULL`] when every place is passed on, else what `look` says.
fn walk<T>(mut look: impl FnMut(u8) -> Result<Found<T>, String>) -> Result<Step<T>, String> {
    for k in 1..=LAST {
        match look(k)? {
            Found::Free(taken) => return Ok(Step::Take(k, taken)),
            Found::Held => return Ok(Step::HandOver(k)),
            Found::Foreign => return Err(FOREIGN.to_owned()),
            Found::Replaced => {}
        }
    }
    Err(FULL.to_owned())
}

/// What the judgement over the listener means for the walk. Not known (nobody answers) is an ordinary held place.
///
/// Pattern: Adapter (the verdict of [`crate::holder::judge`] as a finding of the walk); the one place that maps them.
#[cfg(target_os = "linux")]
fn found<T>(peer: Option<&fs_rpc::Peer>, own: &fs_rpc::Own) -> Found<T> {
    use crate::holder::{Seen, judge};

    match peer.map(|peer| judge(peer, own)) {
        Some(Seen::Replaced) => Found::Replaced,
        Some(Seen::ForeignUser) => Found::Foreign,
        Some(Seen::Current | Seen::Stranger) | None => Found::Held,
    }
}

/// Who holds the place at `socket`, seen from the file of this start (not known when that file cannot be read: held).
///
/// Builds a runtime of its own and blocks on it: it must never be reached from inside a runtime (tokio panics there).
#[cfg(target_os = "linux")]
fn holder_of<T>(socket: &Path) -> Found<T> {
    use crate::holder::{listener, own};

    let Some(own) = std::env::current_exe().ok().and_then(|exe| own(&exe)) else {
        return Found::Held;
    };
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return Found::Held;
    };
    found(runtime.block_on(listener(socket)).as_ref(), &own)
}

/// Elsewhere nothing is looked at.
#[cfg(not(target_os = "linux"))]
fn holder_of<T>(_: &Path) -> Found<T> {
    Found::Held
}

/// Say one sentence of the host to the person (`texts/`).
fn tell(id: &str, program: &str) {
    eprintln!("{}", said(id, program, &session_locale()));
}

/// What a start holds: the place of its window (until it is closed) and the number of that window (`#1` is the first).
pub(crate) type Place = (Option<instance::Guard>, Option<u8>);

/// The single instance of the program: the window holds the place and is `#1` (`#k` behind windows of a replaced file); with `--new-instance` the window takes the
/// smallest free place `2..=9` (`slots.rs`). Nothing to hold: no program, no endpoint, or a picture, which has no window to protect
/// (a picture with `--new-instance` takes no place at all and hands nothing over). `Err(code)` this start ends (handed over: success).
/// A start that draws a picture takes the place only to learn who has it: a running window gets the words, else it lets go at once.
pub(crate) fn single(
    program: Option<&str>,
    args: &[String],
    picture: bool,
    new_window: bool,
    folder: bool,
) -> Result<Place, ExitCode> {
    let Some(name) = program else {
        return Ok((None, None));
    };
    let failed = |line: &str| {
        eprintln!("fs-starter: {line}");
        ExitCode::from(Exit::FAILED.code())
    };
    if new_window {
        if picture {
            return Ok((None, None));
        }
        let program = ProgramName::parse(name)
            .ok_or_else(|| failed(&format!("{}: {name}", instance::NAME_INVALID)))?;
        let of = |k| endpoint_of(&program, k);
        return match claim_next(&of, instance::words_are_a_start) {
            Ok(Some((k, guard))) => Ok((Some(guard), Some(k))),
            Ok(None) => {
                eprintln!("fs-starter: {}", instance::OFF);
                Ok((None, None))
            }
            Err(e) => {
                let code = failed(&e);
                tell(REFUSED, name);
                Err(code)
            }
        };
    }
    let Some(first) = instance::endpoint_for(name).map_err(|e| failed(&e))? else {
        eprintln!("fs-starter: {}", instance::OFF);
        return Ok((None, None));
    };
    // a good name, else `endpoint_for` had refused it
    let program = ProgramName::parse(name)
        .ok_or_else(|| failed(&format!("{}: {name}", instance::NAME_INVALID)))?;
    let of = |k: u8| match k {
        1 => Some(first.clone()),
        _ => endpoint_of(&program, k),
    };
    let refused = |e: &str| {
        let code = failed(e);
        tell(REFUSED, name);
        code
    };
    let mut passed = false;
    let step = walk(|k| {
        let path = of(k).ok_or_else(|| instance::OFF.to_owned())?;
        if let Some(guard) = instance::claim_free(&path, instance::words_are_a_start)? {
            return Ok(Found::Free(guard));
        }
        let found = holder_of(&path);
        passed |= matches!(found, Found::Replaced);
        Ok(found)
    });
    if passed {
        tell(REPLACED, name);
    }
    match step.map_err(|e| refused(&e))? {
        Step::Take(k, guard) => Ok(((!picture).then_some(guard), Some(k))),
        Step::HandOver(k) => {
            // a folder of modules is no word a running window can take: it keeps the modules it was started with
            if folder {
                eprintln!("fs-starter: {RUNNING_WINDOW}");
                tell(RUNNING_WINDOW_TEXT, name);
                return Err(ExitCode::from(Exit::USAGE.code()));
            }
            let path = of(k).ok_or_else(|| refused(instance::OFF))?;
            instance::hand_over(&path, args, InstanceTimes::default()).map_err(|e| refused(&e))?;
            eprintln!("fs-starter: {}", instance::HANDED_OVER);
            tell(HANDED, name);
            Err(ExitCode::from(Exit::DONE.code()))
        }
    }
}

#[cfg(test)]
#[path = "slots_tests.rs"]
mod tests;

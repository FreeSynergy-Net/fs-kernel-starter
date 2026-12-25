//! MIGRATION FACET (counted; deleted at count 0 in the gate wave, card in the CHECKLIST): the name of a module's heartbeat channel.
//!
//! The old rpc family (fs-rpc 0.14) beats on `<module>.beat`, the new family (0.17) on `<module>.sock.beat`; only the NAME changed, the
//! bytes and the ask are the same (C1, from code). Rules (pair 1 + pair 2, 24.12.):
//! 1. ONE name per module, chosen by its INSTALLED family (the module's version against [`OLD_FAMILY`]); never "try both". A module that is
//!    not in the list is of the new family: when it answers on the other name only, it is simply not alive.
//! 2. A beat counts only as a LIVE answer on the chosen name within the bound, never as a file; the file must be a socket of this user, no
//!    link, no group or other bit (the same owner-only floor on both names).
//! 3. A live answer on the OTHER name as well is a visible conflict (`heartbeat-both-names`), never a silent pick (asked only to find that).
//!
//! The new name is reached through `fs_rpc::ask_beat` of 0.14.4 by the carrier path `<module>.sock.sock` (it takes the last extension away
//! and puts `beat`): C1 confirms the trick; the carrier file is never opened. The facet ends with the move to rpc 0.17.
//!
//! Pattern: Strategy (the family decides the name) over one Facade function.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::range::Version;
use fs_forms_run::Coded;

use super::service::{UNREACHABLE, beat_cause, cause};

/// THE COUNT of this facet, as data (C1's list, by the release Cargo.lock): the modules still on the old family and the HIGHEST version
/// that is. A module of any other name, or a later version, is of the new family. Count 0 = this table is empty = the facet is deleted.
const OLD_FAMILY: &[(&str, (u64, u64, u64))] = &[
    ("person", (0, 8, 0)),
    ("workflow", (0, 4, 2)),
    ("settings", (0, 12, 1)),
    ("catalog", (0, 11, 2)),
    ("files", (0, 2, 0)),
    ("group", (0, 4, 1)),
    ("planning", (0, 7, 3)),
    ("survey", (0, 0, 2)),
    ("table", (0, 0, 4)),
    ("recipe", (0, 0, 1)),
    ("document", (0, 0, 1)),
    ("drawing", (0, 0, 2)),
    ("event", (0, 5, 2)),
    ("capture", (0, 0, 9)),
];

/// The bound of one ask.
const BOUND: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    Old,
    New,
}

fn family_of(module: &str, version: &Version) -> Family {
    let old = OLD_FAMILY.iter().any(|(name, (a, b, c))| {
        *name == module && (version.major, version.minor, version.patch) <= (*a, *b, *c)
    });
    // TESTS ONLY (feature `test-support`, never in a release): the fake modules of the tests are built on this starter's own rpc family, whatever
    // their names are, so a module that is not in the list is of the OLD family there.
    let unlisted_is_old =
        cfg!(feature = "test-support") && !OLD_FAMILY.iter().any(|(n, _)| *n == module);
    if old || unlisted_is_old {
        Family::Old
    } else {
        Family::New
    }
}

/// The path that `fs_rpc::ask_beat` turns into `<module>.sock.beat`: `<module>.sock` with `.sock` added.
fn new_name_carrier(socket: &Path) -> PathBuf {
    let mut text = socket.as_os_str().to_owned();
    text.push(".sock");
    PathBuf::from(text)
}

/// The beat file of a family, as it stands on disk (checked on Unix only).
#[cfg(unix)]
fn file_of(socket: &Path, family: Family) -> PathBuf {
    match family {
        Family::Old => fs_rpc::companion_path(socket, "beat"),
        Family::New => fs_rpc::companion_path(&new_name_carrier(socket), "beat"),
    }
}

/// The path handed to `ask_beat` to reach the beat file of `family`.
fn ask_path(socket: &Path, family: Family) -> PathBuf {
    match family {
        Family::Old => socket.to_owned(),
        Family::New => new_name_carrier(socket),
    }
}

/// Only a socket of this user, no link, no group or other bit.
#[cfg(unix)]
fn owner_only(file: &Path) -> bool {
    use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _, PermissionsExt as _};
    // SAFETY: `geteuid` is a plain system call without arguments that cannot fail.
    let me = unsafe { libc::geteuid() };
    std::fs::symlink_metadata(file).is_ok_and(|m| {
        m.file_type().is_socket() && m.uid() == me && m.permissions().mode().trailing_zeros() >= 6
    })
}

/// A live answer on the beat channel of `family`, or why not.
async fn live(socket: &Path, family: Family) -> Result<fs_rpc::Pulse, fs_rpc::BeatError> {
    #[cfg(unix)]
    if !owner_only(&file_of(socket, family)) {
        return Err(fs_rpc::BeatError::Refused);
    }
    fs_rpc::ask_beat(&ask_path(socket, family), BOUND).await
}

/// The heartbeat of module `module` (installed `version`) whose service socket is `socket`.
pub(super) async fn beat_of(
    module: &str,
    version: &Version,
    socket: &Path,
) -> Result<fs_rpc::Pulse, Coded> {
    let family = family_of(module, version);
    let other = match family {
        Family::Old => Family::New,
        Family::New => Family::Old,
    };
    match live(socket, family).await {
        Ok(pulse) => {
            // visible, never silent: the other name answers live as well (a half upgrade)
            if live(socket, other).await.is_ok() {
                return Err(cause(UNREACHABLE, module, "heartbeat-both-names"));
            }
            Ok(pulse)
        }
        Err(why) => Err(cause(UNREACHABLE, module, beat_cause(&why))),
    }
}

/// What one beat name says before an end.
#[cfg(unix)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Name {
    /// Nobody beats here: the file is not there, or it is a leftover that refuses the connection (a dead process).
    Absent,
    /// A live answer.
    Live,
    /// Anything else: no answer in the bound, a hang-up, a refusal, a file that is not owner-only, an unreadable place. The process may be
    /// alive and holding unsaved data, so this is never "no heartbeat".
    Unclear,
}

/// The state of the beat name of `family` of the service on `socket`.
#[cfg(unix)]
async fn name_of(socket: &Path, family: Family) -> Name {
    use std::io::ErrorKind as K;
    let file = file_of(socket, family);
    match std::fs::symlink_metadata(&file) {
        Err(e) if e.kind() == K::NotFound => return Name::Absent,
        Err(_) => return Name::Unclear,
        Ok(_) if !owner_only(&file) => return Name::Unclear,
        Ok(_) => {}
    }
    match tokio::time::timeout(BOUND, tokio::net::UnixStream::connect(&file)).await {
        Ok(Err(e)) if matches!(e.kind(), K::NotFound | K::ConnectionRefused) => Name::Absent,
        Ok(Ok(stream)) => {
            drop(stream);
            if live(socket, family).await.is_ok() {
                Name::Live
            } else {
                Name::Unclear
            }
        }
        _ => Name::Unclear,
    }
}

/// The path to ask the SAVE on before a replaced service is ended: the one name that answers live now (the running process may be older or
/// newer than the installed family, so both names are looked at, never the table). `Ok(None)`: on BOTH names nobody beats (the file is not
/// there or the connection is refused): no heartbeat, nothing to save.
///
/// # Errors
/// `heartbeat-both-names` when both names answer; `heartbeat-unclear` when no name answers live and one of them is not plainly absent (no
/// answer in the bound, a hang-up, a file that is not owner-only): then nothing is saved and nothing is ended.
#[cfg(unix)]
pub(crate) async fn save_path(socket: &Path) -> Result<Option<PathBuf>, &'static str> {
    match (
        name_of(socket, Family::Old).await,
        name_of(socket, Family::New).await,
    ) {
        (Name::Live, Name::Live) => Err("heartbeat-both-names"),
        (Name::Live, _) => Ok(Some(ask_path(socket, Family::Old))),
        (_, Name::Live) => Ok(Some(ask_path(socket, Family::New))),
        (Name::Absent, Name::Absent) => Ok(None),
        _ => Err("heartbeat-unclear"),
    }
}

/// Where there are no beat files (no Unix socket): the save is asked on the name of the socket as before; no name is looked at (the update
/// road of a Windows build is the pipe of fs-rpc).
///
/// # Errors
/// Never.
#[cfg(not(unix))]
#[allow(clippy::unused_async)] // the same call as on Unix
pub(crate) async fn save_path(socket: &Path) -> Result<Option<PathBuf>, &'static str> {
    Ok(Some(socket.to_owned()))
}

#[cfg(all(test, unix))]
#[path = "beat_facet_tests.rs"]
mod tests;

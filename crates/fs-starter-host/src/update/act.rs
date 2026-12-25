//! The real [`Act`]: the heartbeat `save` and the end of a module service through fs-rpc, and the exec of the own file.
//!
//! Pattern: Adapter (fs-rpc's `ask_save` and `stop_server`, the system's `exec`, to the `Act` strategy). Nothing is ended before its
//! save answered; a save that failed leaves the service running.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use fs_rpc::{Saved, ask_save, stop_server};

use super::marker::Marker;
use super::watch::Act;

/// How long the service may take to save.
const SAVE_LIMIT: Duration = Duration::from_secs(10);

/// How long ending it may take (the call of fs-rpc has none of its own; `fs-rpc` `handshake.rs` wraps it the same way).
const STOP_LIMIT: Duration = Duration::from_secs(5);

/// Ask the service on `socket` to save (heartbeat `save`), then end it (`Control.stop`): the one road for the update watcher and for
/// the check before a service is used. `Ok(None)`: no heartbeat answers on either name, nothing was ended. Must run on a `LocalSet`.
///
/// # Errors
/// A word that says why; a failed save leaves the service running.
pub(crate) async fn end_service(socket: &Path) -> Result<Option<Saved>, String> {
    // the save is asked on the name that answers live (old `<module>.beat` or new `<module>.sock.beat`), never on one name by guess
    let Some(beat) = crate::sources::save_path(socket).await? else {
        return Ok(None);
    };
    match ask_save(&beat, SAVE_LIMIT).await {
        Ok(Saved::Failed) => Err("save-failed".to_owned()),
        Ok(saved) => tokio::time::timeout(STOP_LIMIT, stop_server(socket))
            .await
            .map_err(|_| "end-timeout".to_owned())?
            .map(|()| Some(saved))
            .map_err(|e| format!("end-{:?}", e.kind())),
        Err(e) if is_not_running(&e) => Ok(None),
        Err(e) => Err(format!("save-{:?}", e.kind())),
    }
}

/// End the service on `socket` through `Control.stop` WITHOUT a save first: for a service that gives no heartbeat (its beat file is stale or
/// not there), so nothing can be saved from it. The caller has already judged that it is a replaced program file of this user and module
/// (`outdated.rs`); nothing is sent to a process that was not judged. Must run on a `LocalSet`.
///
/// # Errors
/// A word that says why: the service stays.
#[cfg(target_os = "linux")]
pub(crate) async fn end_unsaved(socket: &Path) -> Result<(), String> {
    tokio::time::timeout(STOP_LIMIT, stop_server(socket))
        .await
        .map_err(|_| "end-timeout".to_owned())?
        .map_err(|e| format!("end-{:?}", e.kind()))
}

/// The act of the host.
pub struct RpcAct {
    /// The own program file as it was at the start (never `current_exe` later: after a replacement it can read `... (deleted)`).
    pub own_exe: PathBuf,
    /// The name the host was called by (`argv[0]`): `fs-<name>` stands for a program, so a restart keeps it.
    pub called: OsString,
    /// The words the host was started with (without the program).
    pub args: Vec<OsString>,
    /// The mark the next start reads.
    pub marker: Option<Marker>,
    /// The version that runs.
    pub version: String,
}

impl Act for RpcAct {
    fn end_module(&self, module: &str) -> Result<Option<Saved>, String> {
        let socket = fs_rpc::default_socket(module).ok_or("no-socket")?;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|_| "runtime".to_owned())?;
        let local = tokio::task::LocalSet::new();
        local.block_on(&runtime, end_service(&socket))
    }

    #[cfg(unix)]
    fn restart_own(&self) -> Result<(), String> {
        use super::marker::{Mark, State};
        use std::os::unix::process::CommandExt;
        if let Some(m) = &self.marker {
            let mut mark = Mark::running(&self.version, true);
            mark.state = State::Restarted;
            m.write(&mark)
                .map_err(|e| format!("marker-{:?}", e.kind()))?;
        }
        // only returns on failure
        let e = self.again().exec();
        Err(format!("exec-{:?}", e.kind()))
    }

    #[cfg(not(unix))]
    fn restart_own(&self) -> Result<(), String> {
        Err("restart-not-built-on-this-system".to_owned())
    }
}

#[cfg(unix)]
impl RpcAct {
    /// The own file with the call name and the words of this start.
    fn again(&self) -> std::process::Command {
        use std::os::unix::process::CommandExt;
        let mut command = std::process::Command::new(&self.own_exe);
        command.arg0(&self.called).args(&self.args);
        command
    }
}

fn is_not_running(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
    )
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn a_restart_keeps_the_name_the_host_was_called_by() {
        // `current_exe` of a link is the real file: without the name a restarted `fs-tasks` would be a bare `fs-starter`
        let act = RpcAct {
            own_exe: "/usr/bin/fs-starter".into(),
            called: "fs-tasks".into(),
            args: vec!["--sample-data".into()],
            marker: None,
            version: String::new(),
        };
        assert_eq!(
            format!("{:?}", act.again()),
            r#"["/usr/bin/fs-starter"] "fs-tasks" "--sample-data""#
        );
    }
}

//! The modes of the fake module that are about the heartbeat: `hung` (a stuck old service: it listens on the socket and never answers
//! anything, no heartbeat, no `Control.stop`), `nobeat` (no heartbeat) and `newbeat` (it beats on the NEW name `<module>.sock.beat`, as a
//! module of the 0.17 family does). With `FAKE_SAVE_MARK=<file>` a save asked on its heartbeat writes that file and answers `saved`.
//!
//! Pattern: Test double (a service that beats, or stays silent, the way the test wants).

use std::path::{Path, PathBuf};

use fs_rpc::{Heartbeat, Saved};

/// Makes the folder of `socket`, removes an old socket file, listens owner-only, and never returns.
///
/// # Errors
/// The folder, the socket or its mode could not be made.
#[cfg(unix)]
pub fn listen_and_never_answer(socket: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if let Some(dir) = socket.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let _ = std::fs::remove_file(socket);
    let _listener = std::os::unix::net::UnixListener::bind(socket)?;
    std::fs::set_permissions(socket, std::fs::Permissions::from_mode(0o600))?;
    loop {
        std::thread::sleep(std::time::Duration::from_secs(3600));
    }
}

/// The heartbeat of the mode: none for `nobeat`, on `<module>.sock.beat` for `newbeat`, else on `<module>.beat`.
///
/// # Errors
/// The beat channel could not be started.
pub fn beating(mode: &str, socket: &Path) -> std::io::Result<Option<Heartbeat>> {
    let path: PathBuf = match mode {
        "nobeat" => return Ok(None),
        "newbeat" => {
            let mut text = socket.as_os_str().to_owned();
            text.push(".sock");
            PathBuf::from(text)
        }
        _ => socket.to_owned(),
    };
    let beat = Heartbeat::start(&path)?;
    if let Some(mark) = std::env::var_os("FAKE_SAVE_MARK") {
        beat.on_save(move || {
            let _ = std::fs::write(&mark, "saved");
            Saved::Saved
        });
    }
    Ok(Some(beat))
}

/// Windows: no Unix socket, the mode is not offered.
///
/// # Errors
/// Always: `Unsupported`.
#[cfg(not(unix))]
pub fn listen_and_never_answer(_socket: &Path) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "the mode hung needs a Unix socket",
    ))
}

//! The mode `hung` of the fake module: a stuck old service. It listens on the socket and never answers anything (no heartbeat, no
//! `Control.stop`), so the tests of the host can see what it does with a replaced service that does not end.
//!
//! Pattern: Test double (a service that accepts and stays silent).

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Makes the folder of `socket`, removes an old socket file, listens owner-only, and never returns.
///
/// # Errors
/// The folder, the socket or its mode could not be made.
pub fn listen_and_never_answer(socket: &Path) -> std::io::Result<()> {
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

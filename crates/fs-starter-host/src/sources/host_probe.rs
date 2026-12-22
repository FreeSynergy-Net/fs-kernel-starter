//! Asks the host program for its version: one short run of the checked file, capped in time and in bytes.
//!
//! Pattern: Facade over `std::process` (the one place a program is run only to be asked).

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::host_package::HostPackage;

/// What `file <version_arg>` printed (cut at `version_bytes`).
///
/// # Errors
/// `host-unreadable`: it did not start, did not end in time (it is ended), ended with a code other than 0, or printed no text.
pub(super) fn ask_version(file: &Path, package: &HostPackage) -> Result<String, &'static str> {
    let (within, cap) = package.limits();
    let mut command = Command::new(file);
    // the starter's environment is not handed on (a variable of the person must not change what the host says); Windows needs its own
    // variables to start a program at all
    #[cfg(unix)]
    command.env_clear().env("PATH", package.probe_path);
    let mut child = command
        .arg(package.version_arg)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "host-unreadable")?;
    let out = child.stdout.take().ok_or("host-unreadable")?;
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = out.take(cap as u64).read_to_end(&mut buf);
        buf
    });
    let limit = Instant::now() + within;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if Instant::now() < limit => std::thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("host-unreadable");
            }
        }
    };
    let text = reader.join().map_err(|_| "host-unreadable")?;
    if !status.success() {
        return Err("host-unreadable");
    }
    String::from_utf8(text).map_err(|_| "host-unreadable")
}

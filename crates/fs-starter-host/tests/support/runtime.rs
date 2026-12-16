//! The runtime folder of a test that starts a host or a module service: a tempdir below the runtime folder of the person (`XDG_RUNTIME_DIR`,
//! where sockets belong; paths stay short for the socket limit) or, without it, below `CARGO_TARGET_TMPDIR` (never /tmp, CLAUDE.md 4a2). What
//! was started in it is ended before the folder goes: a service started by the host (the settings service of the person, the services of
//! modules) has no owner after the test, and with its socket folder removed nobody can reach it; it ran for hours.
//!
//! Ends by SOCKET only: every `*.sock` of `<runtime>/freesynergy/` is asked to stop (`fs_rpc::stop_server`, the way the production code ends
//! a service); nothing is ended by name or by pid, so no service of another run is touched. On Windows a service is a pipe named by module and
//! person (no folder to look in): there the module fixtures (`inproc`) end their own services, and this only keeps the folder.
//!
//! Pattern: RAII / Guard (the folder and the end of what runs in it, in one value).

use std::path::Path;
use std::time::Duration;

/// A plain temporary folder inside `CARGO_TARGET_TMPDIR` (never /tmp): for what a test needs besides a runtime folder.
pub fn tempdir() -> tempfile::TempDir {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).unwrap();
    tempfile::tempdir_in(base).unwrap()
}

/// A folder for SOCKETS: a Unix socket path has about 100 characters at most, and `target/tmp/<dir>/freesynergy/<module>.sock` of a long
/// module name is more. So the base is the runtime folder of the person that runs the tests (`XDG_RUNTIME_DIR` of the process, read once,
/// the place sockets belong to and the production code uses), when it is short; else `CARGO_TARGET_TMPDIR`. Only tiny sockets live there.
pub fn socket_tempdir() -> tempfile::TempDir {
    static BASE: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    let base = BASE.get_or_init(|| {
        std::env::var_os("XDG_RUNTIME_DIR")
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_absolute() && p.is_dir() && p.as_os_str().len() <= 30)
            .unwrap_or_else(|| Path::new(env!("CARGO_TARGET_TMPDIR")).to_path_buf())
    });
    std::fs::create_dir_all(base).unwrap();
    tempfile::Builder::new()
        .prefix("fs")
        .rand_bytes(5)
        .tempdir_in(base)
        .unwrap()
}

/// A runtime folder that ends the services in it when it is dropped, then removes itself.
pub struct Runtime {
    dir: tempfile::TempDir,
}

impl Runtime {
    /// A new, empty runtime folder below `CARGO_TARGET_TMPDIR`.
    pub fn new() -> Self {
        Self {
            dir: socket_tempdir(),
        }
    }

    /// The folder (what `XDG_RUNTIME_DIR` is set to).
    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    /// The sockets of the services below this folder.
    fn sockets(&self) -> Vec<std::path::PathBuf> {
        let Ok(entries) = std::fs::read_dir(self.dir.path().join("freesynergy")) else {
            return Vec::new();
        };
        entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "sock"))
            .collect()
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Runtime {
    /// Ends what runs in the folder (a service that is gone already is no error), before the folder is removed.
    fn drop(&mut self) {
        let sockets = self.sockets();
        if sockets.is_empty() {
            return;
        }
        let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        else {
            return;
        };
        // `stop_server` spawns local tasks: it needs a `LocalSet`
        let local = tokio::task::LocalSet::new();
        for socket in sockets {
            let _ = local.block_on(&runtime, async {
                tokio::time::timeout(Duration::from_secs(5), fs_rpc::stop_server(&socket)).await
            });
        }
    }
}

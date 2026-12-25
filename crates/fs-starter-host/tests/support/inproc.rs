//! The host library in THIS test process against the fake module as a service process: the registry reads a made-up `modules/<name>/`
//! folder, and the sources start the fake from it (`ensure_single`), exactly as the window does. The environment (a runtime folder of its
//! own, `FAKE_MODULE`, `FAKE_IDLE_MS`) is set ONCE per test binary, before the first service starts; one binary uses one module name.
//!
//! Pattern: Fixture (a module folder and the sources over it). `setup` runs on every system (the service is reached by `fs_rpc::default_socket`:
//! a Unix socket in the runtime folder, a Windows pipe named by module and person), so does `setup_many`; `is_up` asks whether a service of that socket is there.

use std::path::{Path, PathBuf};
use std::sync::{Once, OnceLock};

use fs_starter_host::registry::SystemPackaged;
use fs_starter_host::sources::{Limits, Modules, StarterSources};
use tempfile::TempDir;

use super::install::{fake_module, place_program};

static ENV: Once = Once::new();
static RUNTIME: OnceLock<TempDir> = OnceLock::new();
static IDLE: OnceLock<u32> = OnceLock::new();
/// One fixture at a time on Windows: the pipe is named by module and person, not by a runtime folder, so two tests of one binary that
/// start the module would end and start it under each other (the same rule as `install::Install`).
#[cfg(windows)]
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The idle time of the fake is set ONCE per test binary (environment); a test that asks for another one would silently get the first: refuse loudly.
fn same_idle(idle_ms: u32) {
    let set = *IDLE.get_or_init(|| idle_ms);
    assert_eq!(
        set, idle_ms,
        "FAKE_IDLE_MS is set once per test file ({set} ms); this test asks for {idle_ms} ms: put it in a test file of its own"
    );
}

/// `commands.json` of `module` with ONE command of its own name space: `<module>.<capability>` (the key the service gets is the capability).
pub fn commands_of(module: &str, capability: &str) -> String {
    format!(
        r#"{{"module":"{module}","version":"0.1.0","contract_version":"0.1.0","contract":"{module}","scope":"own-contract","commands":[{{"capability":"{capability}","call":"x","access":"write","help":{{"topic":"t","text":{{"en":"e","de":"d"}}}}}}]}}"#
    )
}

/// A bundled module folder with the fake as its service, and the sources of the host over it.
pub struct InProc {
    pub sources: StarterSources,
    /// The socket the service of the module is reached on.
    pub socket: PathBuf,
    dir: TempDir,
    #[cfg(windows)]
    _one: std::sync::MutexGuard<'static, ()>,
}

/// Whether a service answers on `socket`: the socket file is there (Unix, as the tests always asked), the heartbeat of fs-rpc answers (Windows,
/// where a pipe has no file to look for).
#[cfg(unix)]
pub fn is_up(socket: &Path) -> bool {
    socket.exists()
}

#[cfg(windows)]
pub fn is_up(socket: &Path) -> bool {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime
        .block_on(fs_rpc::ask_beat(
            socket,
            std::time::Duration::from_millis(500),
        ))
        .is_ok()
}

/// The file in which the fake module notes every read (`form scope`, one line each); one per test binary.
pub fn read_log() -> PathBuf {
    RUNTIME
        .get_or_init(super::runtime::socket_tempdir)
        .path()
        .join("reads.log")
}

/// How often `scope` was read so far (all forms).
#[must_use]
pub fn reads_in(scope: &str) -> usize {
    std::fs::read_to_string(read_log()).map_or(0, |t| {
        t.lines()
            .filter(|l| l.split(' ').nth(1) == Some(scope))
            .count()
    })
}

/// The socket of the service of `module`: its file in the runtime folder (Unix) or its pipe (Windows).
#[cfg(unix)]
fn socket_for(runtime: &Path, module: &str) -> PathBuf {
    runtime.join("freesynergy").join(format!("{module}.sock"))
}

#[cfg(windows)]
fn socket_for(_: &Path, module: &str) -> PathBuf {
    fs_rpc::default_socket(module).expect("a pipe name")
}

/// The module `module` (`forms.json` and `commands.json` as given); the fake ends after `idle_ms` without a connection.
pub fn setup(module: &str, forms: &str, commands: &str, idle_ms: u32) -> InProc {
    setup_cold(module, forms, commands, idle_ms, 0, Limits::default())
}

/// [`setup`] for a COLD start: the fake listens only `start_ms` after it was started (`FAKE_START_MS`, set once per test binary, like the
/// idle time) and the host has the borders `limits` (`Limits::start` is the wait for the listening).
pub fn setup_cold(
    module: &str,
    forms: &str,
    commands: &str,
    idle_ms: u32,
    start_ms: u32,
    limits: Limits,
) -> InProc {
    #[cfg(windows)]
    let one = ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let runtime = RUNTIME
        .get_or_init(super::runtime::socket_tempdir)
        .path()
        .to_owned();
    same_idle(idle_ms);
    ENV.call_once(|| {
        // SAFETY: before the first service starts and before anything else of this binary reads the environment; every test of the
        // binary calls `setup` first, and `Once` lets only one of them write.
        unsafe {
            std::env::set_var("XDG_RUNTIME_DIR", &runtime);
            std::env::set_var("FAKE_MODULE", module);
            std::env::set_var("FAKE_IDLE_MS", idle_ms.to_string());
            std::env::set_var("FAKE_READ_LOG", read_log());
            std::env::set_var("FAKE_START_MS", start_ms.to_string());
            std::env::remove_var("FAKE_MODE");
        }
    });
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join(module);
    std::fs::create_dir_all(folder.join("catalog")).unwrap();
    std::fs::write(folder.join("catalog/forms.json"), forms).unwrap();
    std::fs::write(folder.join("catalog/commands.json"), commands).unwrap();
    place_program(
        &fake_module(),
        &fs_kernel_trusted_path::program_file(&folder, fs_kernel_trusted_path::SERVICE_STEM),
    );
    let modules = Modules::load(
        dir.path(),
        Path::new("/nonexistent"),
        &SystemPackaged::new(),
    );
    assert!(modules.find(module).is_some(), "{:?}", modules.refused());
    InProc {
        sources: StarterSources::new(modules, limits).registered(&super::composition::registered()),
        socket: socket_for(&runtime, module),
        dir,
        #[cfg(windows)]
        _one: one,
    }
}

/// Several modules at once (each a copy of the fake in its own folder; the fake takes the name of its folder: `FAKE_MODULE=by-folder`). `modules` are
/// `(name, commands.json)`, all with the forms `forms`; the fake ends after `idle_ms` without a connection. One binary uses one of `setup` / `setup_many`.
pub fn setup_many(modules: &[(&str, String)], forms: &str, idle_ms: u32) -> InProc {
    #[cfg(windows)]
    let one = ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let runtime = RUNTIME
        .get_or_init(super::runtime::socket_tempdir)
        .path()
        .to_owned();
    same_idle(idle_ms);
    ENV.call_once(|| {
        // SAFETY: as in `setup`: before the first service starts, `Once` lets one writer through.
        unsafe {
            std::env::set_var("XDG_RUNTIME_DIR", &runtime);
            std::env::set_var("FAKE_MODULE", "by-folder");
            std::env::set_var("FAKE_IDLE_MS", idle_ms.to_string());
            std::env::set_var("FAKE_READ_LOG", read_log());
            std::env::remove_var("FAKE_MODE");
        }
    });
    let dir = tempfile::tempdir().unwrap();
    for (module, commands) in modules {
        let folder = dir.path().join(module);
        std::fs::create_dir_all(folder.join("catalog")).unwrap();
        std::fs::write(folder.join("catalog/forms.json"), forms).unwrap();
        std::fs::write(folder.join("catalog/commands.json"), commands).unwrap();
        place_program(
            &fake_module(),
            &fs_kernel_trusted_path::program_file(&folder, fs_kernel_trusted_path::SERVICE_STEM),
        );
    }
    let loaded = Modules::load(
        dir.path(),
        Path::new("/nonexistent"),
        &SystemPackaged::new(),
    );
    InProc {
        sources: StarterSources::new(loaded, Limits::default())
            .registered(&super::composition::registered()),
        socket: runtime.join("freesynergy"),
        dir,
        #[cfg(windows)]
        _one: one,
    }
}

impl InProc {
    /// Take the program file of `module` away: it stays known, its service cannot be started.
    pub fn break_service(&self, module: &str) {
        let folder = self.dir.path().join(module);
        std::fs::remove_file(fs_kernel_trusted_path::program_file(
            &folder,
            fs_kernel_trusted_path::SERVICE_STEM,
        ))
        .unwrap();
    }

    /// The socket of the service of `module` (for `setup_many`: `socket` is the folder on Unix; on Windows the pipe of the module).
    #[cfg(unix)]
    pub fn socket_of(&self, module: &str) -> PathBuf {
        self.socket.join(format!("{module}.sock"))
    }

    #[cfg(windows)]
    #[allow(clippy::unused_self)] // the same call as on Unix; the pipe is named by module and person, not by the folder of this fixture
    pub fn socket_of(&self, module: &str) -> PathBuf {
        fs_rpc::default_socket(module).expect("a pipe name")
    }
}

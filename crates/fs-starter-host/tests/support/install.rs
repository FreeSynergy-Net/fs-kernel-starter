//! A made-up installation for the tests of the sources: a folder with a copy of the host binary and, next to it, `modules/<name>/`
//! (the bundled modules: `catalog/commands.json`, `catalog/forms.json`, `service`), and a runtime folder of its own. The service is the
//! fake module of this crate (`fs-starter-fake-module`, provider `fake`). Dropping the installation stops the services it started.
//!
//! Pattern: Fixture (Test Data Builder) – a made-up installation folder per test, with a guard that ends its services and serialises the tests.

#![allow(dead_code)] // each test file uses a part

use std::path::{Path, PathBuf};
use std::process::Output;

use tempfile::TempDir;

/// The tree and member forms of the groups module as `forms.json` (the module's field names; the same ones the fake service answers).
pub const GOOD_FORMS: &str = r#"[
 {"name":"tree","version":"1.0","type":"Group",
  "map":{"nodes":"Group","parent":"parent","label":"name","edge-kind":"mode","owner-mark":"mine"},
  "fields":{"parent":"reference","name":"text","mode":"choice","mine":"bool"}},
 {"name":"rows","version":"1.0","type":"Member",
  "map":{"items":"Member","label":"person","columns":["role","level"]},
  "fields":{"person":"reference","role":"reference","level":"text"}}
]"#;

/// What stands at `<module>/service`.
pub enum Service {
    /// A copy of the fake module (made-up groups data).
    Fake,
    /// No program file.
    None,
    /// A symbolic link to the fake module (refused).
    Link,
}

/// A symbolic link `file` to `target`: `symlink` on unix, `symlink_file` on Windows (the runner of the CI is an administrator, so it may create one).
#[cfg(unix)]
pub fn link(target: &Path, file: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, file)
}

#[cfg(windows)]
pub fn link(target: &Path, file: &Path) -> std::io::Result<()> {
    std::os::windows::fs::symlink_file(target, file)
}

/// The fake module service: the EXAMPLE `fs-starter-fake-module` of this crate (see [`example`]).
pub fn fake_module() -> PathBuf {
    example("fs-starter-fake-module")
}

/// The host every test starts instead of the shipped binary: the EXAMPLE `fs-starter-test-host`, the same code over the test system
/// places `<folder of the file>/test-system`, so what is installed on the machine is never read or started (see [`example`]).
pub fn test_host() -> PathBuf {
    example("fs-starter-test-host")
}

/// An EXAMPLE of this crate (not a `[[bin]]`, so no package format ever sees it). `cargo test` builds examples (without a target
/// filter) into `<target>/<profile>/examples/`; the test binary sits in `deps/` (classic layout) or deeper in `build/<package>/<hash>/`
/// (split build dir), so the folders above it are searched. Missing (a run with `--test <name>` builds no examples) is a loud failure,
/// never a silently skipped one.
fn example(name: &str) -> PathBuf {
    let exe = std::env::current_exe().unwrap();
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    exe.ancestors()
        .skip(1)
        .take(6)
        .map(|a| a.join("examples").join(&file))
        .find(|p| p.is_file())
        .unwrap_or_else(|| {
            panic!(
                "the example `{file}` is not built (searched above {}): run `cargo test -p fs-starter-host` (or `cargo build -p fs-starter-host --examples` first)",
                exe.display()
            )
        })
}

/// Test system places with nothing in them (the folder is never made), for the tests that build the sources in their own process.
pub fn no_system() -> fs_starter::SystemPlaces {
    let nowhere = vec![PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("no-system")];
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let me = std::fs::metadata(env!("CARGO_MANIFEST_DIR")).unwrap().uid();
        fs_starter::SystemPlaces::for_test(nowhere, me)
    }
    #[cfg(windows)]
    {
        fs_starter::SystemPlaces::for_test_as_user(nowhere)
    }
}

/// One installation at a time on Windows: the pipe of a module is named by the module and the person, not by a runtime folder, so two
/// tests that start `groups` at once would meet at one pipe (on Unix every test has a socket folder of its own).
#[cfg(windows)]
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(windows)]
thread_local! {
    /// How many installations this thread holds and the one lock they share: a test may have two (`Install::new` twice), and a thread
    /// that waits for its own lock would wait for ever.
    static HELD: std::cell::RefCell<(usize, Option<std::sync::MutexGuard<'static, ()>>)> =
        const { std::cell::RefCell::new((0, None)) };
}

#[cfg(windows)]
fn take() {
    HELD.with(|h| {
        let mut h = h.borrow_mut();
        if h.0 == 0 {
            h.1 = Some(
                ONE_AT_A_TIME
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner),
            );
        }
        h.0 += 1;
    });
}

#[cfg(windows)]
fn give() {
    HELD.with(|h| {
        let mut h = h.borrow_mut();
        h.0 -= 1;
        if h.0 == 0 {
            h.1 = None;
        }
    });
}

pub struct Install {
    pub dir: TempDir,
    pub runtime: TempDir,
}

/// `commands.json` of a module of this version (one command of its own name space).
pub fn commands(module: &str, version: &str) -> String {
    format!(
        r#"{{"module":"{module}","version":"{version}","contract":"{module}","scope":"own-contract","commands":[{{"id":"{module}.task.create","call":"x","capability":"task.create","access":"write","help":{{"topic":"add","text":{{"en":"e","de":"d"}}}}}}]}}"#
    )
}

pub fn groups() -> String {
    format!(
        "{}/../../tests/data/groups.toml",
        env!("CARGO_MANIFEST_DIR")
    )
}

/// Run `c` to its end and return what it said. Its output goes to files, not to pipes: a service the host starts (Windows: the child inherits
/// every inheritable handle, also the write end of a pipe) would keep a pipe open after the host ended, and `Command::output` would wait for
/// the end of that service. A file has no end to wait for.
fn output_of(c: &mut std::process::Command) -> std::io::Result<Output> {
    let dir = tempfile::tempdir()?;
    let (out, err) = (dir.path().join("out"), dir.path().join("err"));
    let mut child = c
        .stdin(std::process::Stdio::null())
        .stdout(std::fs::File::create(&out)?)
        .stderr(std::fs::File::create(&err)?)
        .spawn()?;
    // a host that does not end is a red test with what it said so far, never a hung run
    let until = std::time::Instant::now() + std::time::Duration::from_secs(40);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if std::time::Instant::now() > until {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "the host did not end in 40 s: {:?}\nstdout: {}\nstderr: {}",
                c.get_args().collect::<Vec<_>>(),
                String::from_utf8_lossy(&std::fs::read(&out)?),
                String::from_utf8_lossy(&std::fs::read(&err)?)
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    Ok(Output {
        status,
        stdout: std::fs::read(out)?,
        stderr: std::fs::read(err)?,
    })
}

impl Install {
    pub fn new() -> Self {
        #[cfg(windows)]
        take();
        let dir = tempfile::tempdir().unwrap();
        std::fs::copy(
            test_host(),
            fs_starter::program_file(dir.path(), "fs-starter"),
        )
        .unwrap();
        std::fs::create_dir(dir.path().join("modules")).unwrap();
        Self {
            dir,
            runtime: tempfile::tempdir().unwrap(),
        }
    }

    /// The folder of the module `name` below `modules/` (next to the binary).
    pub fn folder(&self, name: &str) -> PathBuf {
        self.dir.path().join("modules").join(name)
    }

    /// Add a bundled module: its set, its forms and its service.
    pub fn module(&self, name: &str, version: &str, forms: &str, service: &Service) -> &Self {
        let catalog = self.folder(name).join("catalog");
        std::fs::create_dir_all(&catalog).unwrap();
        std::fs::write(catalog.join("commands.json"), commands(name, version)).unwrap();
        std::fs::write(catalog.join("forms.json"), forms).unwrap();
        let fake = fake_module();
        let fake = fake.as_path();
        let file = fs_starter::program_file(&self.folder(name), fs_starter::SERVICE_STEM);
        match service {
            Service::Fake => drop(std::fs::copy(fake, &file).unwrap()),
            Service::None => {}
            Service::Link => link(fake, &file).unwrap(),
        }
        self
    }

    /// The copied host with `args`; `env` is set on top of a clean environment (no session, own HOME and runtime folder).
    pub fn run(&self, args: &[&str], scheme: &str, env: &[(&str, &str)]) -> Output {
        let home = tempfile::tempdir().unwrap();
        let mut c =
            std::process::Command::new(fs_starter::program_file(self.dir.path(), "fs-starter"));
        c.args(args)
            .env("LANG", "en_US.UTF-8")
            .env("FS_COLOR_SCHEME", scheme)
            .env("HOME", home.path())
            .env("XDG_RUNTIME_DIR", self.runtime.path())
            .env("XDG_DATA_HOME", home.path())
            .env("XDG_CONFIG_HOME", home.path())
            .env_remove("FS_RENDER_SCHEME")
            .env_remove("LC_ALL")
            .env_remove("LC_MESSAGES")
            .env_remove("FAKE_MODE");
        for (k, v) in env {
            c.env(k, v);
        }
        // a binary that was just copied can be "busy" while another test forks (the copy's writer is still open in the child)
        for _ in 0..50 {
            match output_of(&mut c) {
                Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                other => return other.unwrap(),
            }
        }
        output_of(&mut c).unwrap()
    }

    /// The sockets of the services this installation started: the files in its runtime folder (Unix), the pipes of its modules (Windows,
    /// where a pipe has no folder to list).
    #[cfg(unix)]
    fn sockets(&self) -> Vec<PathBuf> {
        let Ok(list) = std::fs::read_dir(self.runtime.path().join("freesynergy")) else {
            return Vec::new();
        };
        list.filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "sock"))
            .collect()
    }

    #[cfg(windows)]
    fn sockets(&self) -> Vec<PathBuf> {
        let Ok(list) = std::fs::read_dir(self.dir.path().join("modules")) else {
            return Vec::new();
        };
        list.filter_map(|e| fs_rpc::default_socket(e.ok()?.file_name().to_str()?))
            .filter(|p| p.exists())
            .collect()
    }

    /// Whether the service of `module` was started (its socket or pipe is there).
    #[cfg(unix)]
    pub fn started(&self, module: &str) -> bool {
        self.runtime
            .path()
            .join("freesynergy")
            .join(format!("{module}.sock"))
            .exists()
    }

    #[cfg(windows)]
    #[allow(clippy::unused_self)] // the same call as on Unix; there the runtime folder of the installation is the place, here the pipe is named by module and person
    pub fn started(&self, module: &str) -> bool {
        fs_rpc::default_socket(module).is_some_and(|p| p.exists())
    }
}

impl Drop for Install {
    fn drop(&mut self) {
        let sockets = self.sockets();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        tokio::task::LocalSet::new().block_on(&runtime, async {
            for s in &sockets {
                // a pipe that is gone or a service that does not answer must not hold the end of a test
                let _ = tokio::time::timeout(std::time::Duration::from_secs(10), stop(s)).await;
            }
        });
        #[cfg(windows)]
        give();
    }
}

async fn stop(socket: &Path) -> std::io::Result<()> {
    fs_rpc::stop_server(socket).await
}

//! Starts a module service detached, with its stdout and stderr in the module's log file.
//!
//! Pattern: Decorator over `fs_rpc::CommandStarter` (same start: no input, own session on Unix, detached on Windows; the only
//! difference is where the output goes). The spawn is copied because `CommandStarter` has no way to name the output; a card asks
//! fs-rpc for it, then this copy goes.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;

use fs_rpc::ServerStarter;

use super::file::{ModuleLog, Unavailable};
use crate::state_place::StatePlace;
use fs_kernel_types::{Clock, SystemClock};

/// Where the yellow line goes (the starter's own stderr).
type Say = Arc<dyn Fn(&str) + Send + Sync>;

/// A `ServerStarter` for the service of a module.
pub struct LoggedStarter {
    program: PathBuf,
    args: Vec<OsString>,
    module: String,
    version: String,
    place: Option<StatePlace>,
    limit: u64,
    clock: Arc<dyn Clock>,
    say: Say,
}

impl LoggedStarter {
    /// `program args...` for `module` (its `version` is only written in the header); the log in the standard state place, rotated over `limit` bytes.
    pub fn new<I, S>(
        program: impl Into<PathBuf>,
        args: I,
        module: &str,
        version: &str,
        limit: u64,
    ) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            module: module.to_owned(),
            version: version.to_owned(),
            place: StatePlace::standard(),
            limit,
            clock: Arc::new(SystemClock),
            say: Arc::new(|line| eprintln!("{line}")),
        }
    }

    /// Another state place (tests); `None` has no place, as a system without the variables.
    #[cfg(test)]
    #[must_use]
    pub fn with_place(mut self, place: Option<StatePlace>) -> Self {
        self.place = place;
        self
    }

    /// Another clock (tests).
    #[cfg(test)]
    #[must_use]
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// Another sink for the yellow line (tests).
    #[cfg(test)]
    #[must_use]
    pub fn with_say(mut self, say: impl Fn(&str) + Send + Sync + 'static) -> Self {
        self.say = Arc::new(say);
        self
    }

    fn log(&self) -> Result<File, Unavailable> {
        let place = self
            .place
            .as_ref()
            .ok_or_else(|| Unavailable("no-state-folder".to_owned()))?;
        ModuleLog::new(place, &self.module, self.limit)?
            .open()
            .map_err(|e| Unavailable(format!("{:?}", e.kind())))
    }

    fn spawn(&self, out: Option<&File>) -> io::Result<u32> {
        let mut command = Command::new(&self.program);
        command.args(&self.args).stdin(Stdio::null());
        let (stdout, stderr) = match out.map(|f| (f.try_clone(), f.try_clone())) {
            Some((Ok(a), Ok(b))) => (Stdio::from(a), Stdio::from(b)),
            _ => (Stdio::null(), Stdio::null()),
        };
        command.stdout(stdout).stderr(stderr);
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            // SAFETY: `setsid` is a plain system call (async-signal-safe), the only thing run between fork and exec: a new session, no
            // terminal, and no signal of the caller's group reaches the service (as `fs_rpc::CommandStarter`).
            unsafe {
                command.pre_exec(|| {
                    if libc::setsid() < 0 {
                        return Err(io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
        }
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0000_0208); // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP
        let mut child = command.spawn()?;
        let pid = child.id();
        // the service outlives this call; the thread collects its exit state if it ends early (no zombie)
        std::thread::spawn(move || drop(child.wait()));
        Ok(pid)
    }
}

impl ServerStarter for LoggedStarter {
    fn start(&self) -> io::Result<()> {
        let mut log = match self.log() {
            Ok(file) => Some(file),
            Err(why) => {
                (self.say)(&format!(
                    "fs-starter: yellow service-log-unavailable module={} reason={why}",
                    self.module
                ));
                None
            }
        };
        let pid = self.spawn(log.as_ref())?;
        if let Some(file) = log.as_mut() {
            // after the spawn, for the pid; a failure to write the header does not touch the service
            let _ = writeln!(
                file,
                "# {} start module={} pid={pid} version={}",
                self.clock.now().to_rfc3339().unwrap_or_default(),
                self.module,
                self.version
            );
        }
        Ok(())
    }
}

//! One log file of one module: the checked file name, the private folder, the rotation, the open for appending.
//!
//! Pattern: Value object (`ModuleLog`: a module name that is a checked `ProviderName`, never a raw path join) + Guard (folder 0700,
//! file 0600, no link followed on Unix).

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::PathBuf;

use fs_kernel_types::{CheckedName, ProviderName};

use crate::state_place::StatePlace;

/// Why there is no log for a start: a word for the yellow line (`service-log-unavailable module=M reason=...`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unavailable(pub String);

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The log file of one module.
#[derive(Clone, Debug)]
pub struct ModuleLog {
    folder: PathBuf,
    name: ProviderName,
    limit: u64,
}

impl ModuleLog {
    /// The log of `module` in the log folder of `place`; a file at the start that is larger than `limit` bytes is rotated once.
    ///
    /// # Errors
    /// `name` when the module name is not a provider name (a separator, a dot at the front, ...): nothing is joined to a path then.
    pub fn new(place: &StatePlace, module: &str, limit: u64) -> Result<Self, Unavailable> {
        let name = ProviderName::parse(module).map_err(|_| Unavailable("name".to_owned()))?;
        Ok(Self {
            folder: place.log_folder(),
            name,
            limit,
        })
    }

    fn file(&self, extension: &str) -> PathBuf {
        self.folder.join(format!("{}.{extension}", self.name))
    }

    /// Makes the folder (private), rotates a file over the limit to `<module>.log.1` (the older `.1` is replaced), opens the file for
    /// appending (created private).
    ///
    /// # Errors
    /// The file system refuses (the caller starts the module without a log and says so).
    pub fn open(&self) -> io::Result<File> {
        make_private_folder(&self.folder)?;
        let log = self.file("log");
        if fs::symlink_metadata(&log).is_ok_and(|m| m.len() > self.limit) {
            fs::rename(&log, self.file("log.1"))?;
        }
        let mut options = OpenOptions::new();
        options.append(true).create(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
        }
        options.open(log)
    }
}

#[cfg(unix)]
fn make_private_folder(folder: &std::path::Path) -> io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    fs::set_permissions(folder, fs::Permissions::from_mode(0o700))
}

#[cfg(not(unix))]
fn make_private_folder(folder: &std::path::Path) -> io::Result<()> {
    fs::create_dir_all(folder)
}

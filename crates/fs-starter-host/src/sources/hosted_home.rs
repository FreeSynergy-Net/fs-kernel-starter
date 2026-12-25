//! The home of a module that has only data (a sheet module): its folder has a catalog and no `service`; the program that serves it is
//! the host program (`fs-object-host --module <name> --modules <folder>`), found in a system place, never in the folder.
//!
//! Every check of [`super::home::FolderHome`] stays as strict: the host file is a plain file below a system place, no link on the way,
//! and its version (asked once) meets the need of the module. A host that is missing, too old or unreadable is a NAMED refusal
//! (`host-missing`, `host-too-old`, `host-unreadable`), never a silent skip and never a start.
//!
//! Pattern: Strategy ([`ModuleHome`], the second kind next to `FolderHome`) + Null Object (the refusal is an answer, not a missing value).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use fs_kernel_trusted_path::SERVICE_STEM;
use fs_starter::SystemPlaces;
use semver::Version;

use super::catalog::{FolderCatalog, ModuleCatalog};
use super::home::ModuleHome;
use super::host_need::{HostNeed, said_version};
use super::host_package::HostPackage;
use super::host_probe::ask_version;

/// Where the host program may stand: the system places and the folder of the programs among them.
#[derive(Clone, Debug)]
pub(super) struct HostSeat {
    pub(super) places: SystemPlaces,
    /// The folder the host program is looked for in; `None` where the system has none (the host is then missing).
    pub(super) bin_dir: Option<PathBuf>,
}

impl HostSeat {
    /// The real system: the folder of the starter of the rpm.
    pub(super) fn standard() -> Self {
        Self::of(SystemPlaces::standard())
    }

    /// The program folder of the real system, with these `places`.
    pub(super) fn of(places: SystemPlaces) -> Self {
        #[cfg(unix)]
        let bin_dir = Some(PathBuf::from(fs_kernel_trusted_path::STARTER_DIR));
        #[cfg(not(unix))]
        let bin_dir = None;
        Self { places, bin_dir }
    }
}

/// A module served by the host program.
#[derive(Debug)]
pub(super) struct HostedHome {
    folder: PathBuf,
    module: String,
    packaged: bool,
    /// The need of the catalog; `Err` where the key `host` holds no readable need (said as `host-unreadable`, at the start).
    need: Result<HostNeed, ()>,
    package: HostPackage,
    seat: HostSeat,
    /// What the host said about its version, asked once.
    version: OnceLock<Result<Version, &'static str>>,
}

impl HostedHome {
    /// `None` for a folder that is not absolute.
    pub(super) fn new(
        folder: PathBuf,
        module: &str,
        packaged: bool,
        need: Result<HostNeed, ()>,
        seat: HostSeat,
    ) -> Option<Self> {
        folder.is_absolute().then(|| Self {
            folder,
            module: module.to_owned(),
            packaged,
            need,
            package: HostPackage::STANDARD,
            seat,
            version: OnceLock::new(),
        })
    }

    /// A program file or a link of the folder where only a host is expected: the module would have two ways to start.
    fn has_service_file(&self, suffix: &str) -> bool {
        [
            fs_kernel_trusted_path::program_file_with(&self.folder, SERVICE_STEM, suffix),
            self.folder.join(SERVICE_STEM),
        ]
        .iter()
        .any(|f| std::fs::symlink_metadata(f).is_ok())
    }

    /// The host file, a plain file below a system place.
    fn host_file(&self, suffix: &str) -> Result<PathBuf, &'static str> {
        let dir = self.seat.bin_dir.as_deref().ok_or("host-missing")?;
        let file = fs_kernel_trusted_path::program_file_with(dir, self.package.program, suffix);
        let meta = std::fs::symlink_metadata(&file).map_err(|_| "host-missing")?;
        if meta.file_type().is_symlink() {
            return Err("symlink");
        }
        if !meta.is_file() {
            return Err("not-a-file");
        }
        self.seat.places.check(&file).map_err(|_| "not-system")?;
        Ok(file)
    }
}

impl ModuleHome for HostedHome {
    fn catalog(&self) -> Arc<dyn ModuleCatalog> {
        Arc::new(FolderCatalog(self.folder.clone()))
    }

    fn folder(&self) -> Option<&Path> {
        Some(&self.folder)
    }

    fn packaged(&self) -> bool {
        self.packaged
    }

    fn service(&self, suffix: &str) -> Result<PathBuf, &'static str> {
        let need = self.need.as_ref().map_err(|()| "host-unreadable")?;
        if std::fs::symlink_metadata(&self.folder).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err("symlink");
        }
        // the folder is handed to the host as `--modules`: a packaged module's folder passes the same system check as a service file
        if self.packaged && self.seat.places.check(&self.folder).is_err() {
            return Err("folder-not-system");
        }
        if self.has_service_file(suffix) {
            return Err("host-and-service");
        }
        let file = self.host_file(suffix)?;
        let said = self
            .version
            .get_or_init(|| {
                ask_version(&file, &self.package)
                    .and_then(|t| said_version(&t).ok_or("host-unreadable"))
            })
            .clone()?;
        if need.met_by(&said) {
            Ok(file)
        } else {
            Err("host-too-old")
        }
    }

    fn start_args(&self) -> Vec<OsString> {
        let parent = self.folder.parent().unwrap_or(&self.folder);
        vec![
            self.package.module_arg.into(),
            self.module.clone().into(),
            self.package.modules_arg.into(),
            parent.as_os_str().to_owned(),
        ]
    }
}

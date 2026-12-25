//! Where a module the registry took in lives: a folder of the disk, or compiled into this program. A compiled-in module has NO
//! folder, so nothing can start a program for it or read a file of it from the disk.
//!
//! Pattern: Strategy ([`ModuleHome`]; one object per kind of place, the readers of the host ask the object).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use fs_kernel_trusted_path::SERVICE_STEM;
use fs_starter::SystemPlaces;

use super::catalog::{FolderCatalog, ModuleCatalog};

/// Strategy: what the place of one module has.
pub(super) trait ModuleHome: std::fmt::Debug + Send + Sync {
    /// The catalog files of the module.
    fn catalog(&self) -> Arc<dyn ModuleCatalog>;

    /// The folder on the disk; `None` where the module has none.
    fn folder(&self) -> Option<&Path>;

    /// Brought by the package manager.
    fn packaged(&self) -> bool;

    /// The program file of the service, for program files that end in `suffix`.
    ///
    /// # Errors
    /// A cause word: `no-service`, `ambiguous-service`, `symlink`, `not-a-file`, `not-system`; a hosted module also
    /// `host-missing`, `host-too-old`, `host-unreadable`, `host-and-service`.
    fn service(&self, suffix: &str) -> Result<PathBuf, &'static str>;

    /// The words the service program is started with: its own `serve` unless the home says otherwise.
    fn start_args(&self) -> Vec<OsString> {
        vec![OsString::from("serve")]
    }
}

/// An installed or bundled module: its folder, always an absolute path (a relative one would mean "wherever the person stands").
#[derive(Debug)]
pub(super) struct FolderHome {
    folder: PathBuf,
    packaged: bool,
}

impl FolderHome {
    /// `None` for a path that is not absolute.
    pub(super) fn new(folder: PathBuf, packaged: bool) -> Option<Self> {
        folder.is_absolute().then_some(Self { folder, packaged })
    }
}

impl ModuleHome for FolderHome {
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
        if fs_kernel_trusted_path::is_ambiguous(&self.folder, SERVICE_STEM, suffix) {
            return Err("ambiguous-service");
        }
        let file = fs_kernel_trusted_path::program_file_with(&self.folder, SERVICE_STEM, suffix);
        for p in [&self.folder, &file] {
            let m = std::fs::symlink_metadata(p).map_err(|_| "no-service")?;
            if m.file_type().is_symlink() {
                return Err("symlink");
            }
        }
        if !std::fs::symlink_metadata(&file).is_ok_and(|m| m.is_file()) {
            return Err("not-a-file");
        }
        if self.packaged && SystemPlaces::standard().check(&file).is_err() {
            return Err("not-system");
        }
        Ok(file)
    }
}

/// A module compiled into this program: its catalog is in the program, and it has no program file of its own.
#[cfg(feature = "linked")]
#[derive(Debug)]
pub(super) struct CompiledHome(pub(super) Arc<dyn ModuleCatalog>);

#[cfg(feature = "linked")]
impl ModuleHome for CompiledHome {
    fn catalog(&self) -> Arc<dyn ModuleCatalog> {
        Arc::clone(&self.0)
    }

    fn folder(&self) -> Option<&Path> {
        None
    }

    fn packaged(&self) -> bool {
        false
    }

    fn service(&self, _: &str) -> Result<PathBuf, &'static str> {
        Err("no-service")
    }
}

//! What ONE known module says about itself: its folder, catalog, types, words and service file.
//!
//! Pattern: Delegation (every answer comes from the home of the module, [`ModuleHome`]).

use std::ffi::OsString;

use super::{Arc, Known, ModuleCatalog, Path, PathBuf, TypeRegistry, Version, types, words};
use crate::sources::home_choice;
use crate::sources::hosted_home::HostSeat;

impl Known {
    /// A module in the folder `folder`; `None` when that is not an absolute path.
    #[must_use]
    pub fn in_folder(
        name: impl Into<String>,
        version: Version,
        contract_version: Version,
        folder: impl Into<PathBuf>,
        packaged: bool,
    ) -> Option<Self> {
        Self::in_folder_seen(
            name,
            version,
            contract_version,
            folder,
            packaged,
            &HostSeat::standard(),
        )
    }

    /// [`Self::in_folder`] where the host program of a sheet module is looked for in `seat` (the tests make their own).
    pub(in crate::sources) fn in_folder_seen(
        name: impl Into<String>,
        version: Version,
        contract_version: Version,
        folder: impl Into<PathBuf>,
        packaged: bool,
        seat: &HostSeat,
    ) -> Option<Self> {
        let name = name.into();
        let home = home_choice::home_of(folder.into(), &name, packaged, seat)?;
        Some(Self {
            name,
            version,
            contract_version,
            home,
        })
    }

    /// The words the service program is started with.
    pub(crate) fn start_args(&self) -> Vec<OsString> {
        self.home.start_args()
    }

    /// The folder of the module; `None` for a module compiled into this program.
    #[must_use]
    pub fn folder(&self) -> Option<&Path> {
        self.home.folder()
    }

    /// Brought by the package manager (checked as system place); else bundled or compiled in.
    #[must_use]
    pub fn packaged(&self) -> bool {
        self.home.packaged()
    }

    /// The catalog files of the module.
    pub(in crate::sources) fn catalog(&self) -> Arc<dyn ModuleCatalog> {
        self.home.catalog()
    }

    /// The data types of the module (`types.bin`).
    pub(crate) fn types(&self) -> Result<Option<TypeRegistry>, types::Broken> {
        self.catalog().types()
    }

    /// Whether the module brings words that load ([`words::check_files`]).
    pub(crate) fn check_words(&self) -> Result<bool, String> {
        self.catalog()
            .texts()
            .map_or(Ok(false), |files| words::check_files(files.as_ref()))
    }

    /// The program file of the service: `<folder>/service[.exe]` (`program_file`), never found through PATH or a word of a description. A plain file, no
    /// link on the way; a packaged module also has to pass the system check (owner, not writable by others) for the file itself.
    /// A module compiled into this program has none.
    ///
    /// # Errors
    /// A cause word: `no-service`, `symlink`, `not-a-file`, `not-system`; for a sheet module (catalog key `host`) the program is the host:
    /// `host-missing`, `host-too-old`, `host-unreadable`, `host-and-service` too.
    pub fn service(&self) -> Result<PathBuf, &'static str> {
        self.service_with(fs_kernel_trusted_path::EXE_SUFFIX)
    }

    /// [`Self::service`] for a given ending of program files (tests run the Windows form under Linux, too).
    ///
    /// The file that is checked is the file that is started: only `program_file` counts. Where program files have an ending, a bare
    /// `service` next to `service.exe` is a second candidate the system could start instead; the module is refused: `ambiguous-service`.
    ///
    /// # Errors
    /// As [`Self::service`], plus `ambiguous-service`.
    #[doc(hidden)]
    pub fn service_with(&self, suffix: &str) -> Result<PathBuf, &'static str> {
        self.home.service(suffix)
    }
}

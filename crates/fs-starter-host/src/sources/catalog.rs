//! Where the catalog of a module comes from (its folder, or compiled into this program) and where the host learns which modules
//! there are. A new place is a new object; the readers of the host ask the object.
//!
//! Pattern: Strategy ([`ModuleCatalog`]: the files of ONE module; [`ModuleSource`]: the modules of a build).

use std::path::PathBuf;
use std::sync::Arc;

use fs_components_mf2::DateData;
use fs_forms_run::ModuleWords;
use fs_starter::SystemPlaces;
use fs_kernel_types::describe::TypeRegistry;

use super::known::Modules;
use super::{declared, types, words};

/// Strategy: the catalog files of one module.
pub(super) trait ModuleCatalog: std::fmt::Debug + Send + Sync {
    /// The text of the file `name` (`commands.json`, `forms.json`); `None` where there is none.
    ///
    /// # Errors
    /// A cause word: `symlink`, `too-large`, `read-failed`.
    fn text(&self, name: &str) -> Result<Option<String>, &'static str>;

    /// The data types (`types.bin`).
    ///
    /// # Errors
    /// [`types::Broken`].
    fn types(&self) -> Result<Option<TypeRegistry>, types::Broken>;

    /// The packed texts of the module (`texts/`); `None` where it brings none.
    fn texts(&self) -> Option<Arc<dyn words::TextFiles>>;

    /// The words of the module. `dates`: the date data of the host.
    fn words(&self, module: &str, dates: &Arc<dyn DateData>) -> Option<Arc<dyn ModuleWords>>;
}

/// The catalog in the folder of an installed or bundled module.
#[derive(Debug)]
pub(super) struct FolderCatalog(pub PathBuf);

impl ModuleCatalog for FolderCatalog {
    fn text(&self, name: &str) -> Result<Option<String>, &'static str> {
        declared::read_catalog_text(&self.0, name)
    }

    fn types(&self) -> Result<Option<TypeRegistry>, types::Broken> {
        types::read(&self.0)
    }

    fn texts(&self) -> Option<Arc<dyn words::TextFiles>> {
        words::in_folder(&self.0)
    }

    // an installed module: dates stay neutral, as before
    fn words(&self, module: &str, _: &Arc<dyn DateData>) -> Option<Arc<dyn ModuleWords>> {
        words::PackedWords::of(&self.0, module)
    }
}

/// Strategy: the modules a build knows.
pub trait ModuleSource: Send + Sync {
    /// The modules, seen with the system places of this start.
    fn modules(&self, places: &SystemPlaces) -> Modules;
}

/// The modules next to the binary and in the system folder of the package manager.
#[derive(Clone, Copy, Debug, Default)]
pub struct InstalledFolders;

impl ModuleSource for InstalledFolders {
    fn modules(&self, places: &SystemPlaces) -> Modules {
        Modules::in_places(places)
    }
}

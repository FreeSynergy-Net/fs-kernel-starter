//! The modules the host may bind (plan section 4, border 1): only what the registry took in. Bundled = the folder `modules/` next to
//! the binary; loaded later = only the system folder of the package manager, through the verifier `SystemPackaged` (it refuses all else).
//! A modules folder that is not an absolute path is not read; `--check-system --modules DIR` is made absolute first.
//!
//! Pattern: Registry view (the registry decides; this lists who brought which module; where it lives is its [`ModuleHome`]).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use fs_starter::{SystemPlaces, bundled_modules_dir};

use super::catalog::ModuleCatalog;
use super::home::{FolderHome, ModuleHome};
use super::range::{Version, version};
use super::{order, types, words};
use crate::registry::{Cause, Entry, Refusal, Registry, SystemPackaged};
use fs_types::describe::TypeRegistry;

/// A module the registry knows.
#[derive(Clone, Debug)]
pub struct Known {
    /// The name of the module = its contract = the name of its folder or the key of its maker.
    pub name: String,
    /// The package version its catalog says (`commands.json`): shown to people, and what `requires` of a neighbour asks for.
    pub version: Version,
    /// `contract_version` of its catalog: what the need of a description is compared with.
    pub contract_version: Version,
    /// Where it lives.
    home: Arc<dyn ModuleHome>,
}

/// The modules and their commands.
#[derive(Clone, Debug)]
pub struct Modules {
    /// The system places this view was read from (a packaged service FILE is still checked against the standard ones, [`Known::service`]).
    places: SystemPlaces,
    registry: Registry,
    known: Vec<Known>,
    /// Folders the registry refused, with the reasons (the window names the cause, not "unknown source").
    refused: Vec<(String, Vec<Refusal>)>,
}

impl Modules {
    /// Bundled modules in `bundled` (the host's own folder), loaded ones in `system` (only if `SystemPackaged` accepts them).
    /// A folder that is missing or refused leaves its modules out; the window says "unknown source" for them, never silently binds.
    #[must_use]
    pub fn load(bundled: &Path, system: &Path, verifier: &SystemPackaged) -> Self {
        Self::load_places(Some(bundled), Some(system), verifier)
    }

    /// [`Self::load`] where a place may be missing: `None` reads nothing (no empty path stands for "none").
    fn load_places(
        bundled: Option<&Path>,
        system: Option<&Path>,
        verifier: &SystemPackaged,
    ) -> Self {
        let mut me = Self {
            places: verifier.places().clone(),
            registry: Registry::new(),
            known: Vec::new(),
            refused: Vec::new(),
        };
        if let Some(bundled) = me.rooted(bundled) {
            let before = me.names();
            let got = me.registry.load_bundled(bundled);
            me.report(bundled, got);
            me.take(&before, |name| in_root(bundled, name, false));
        }
        if let Some(system) = me.rooted(system) {
            let before = me.names();
            let got = me.registry.load_packages(system, verifier);
            me.report(system, got);
            me.take(&before, |name| in_root(system, name, true));
        }
        me
    }

    /// The real places: `modules/` next to the binary and the system folder of the modules.
    #[must_use]
    pub fn standard() -> Self {
        Self::in_places(&SystemPlaces::standard())
    }

    /// `modules/` next to the binary and the modules folder of `places`.
    #[must_use]
    pub fn in_places(places: &SystemPlaces) -> Self {
        // A place the system does not have is `None`: nothing is read there (a missing folder is fine, see `report`).
        let system = places.modules();
        // Windows: `modules\` next to the starter is the system folder after the install: read once, as a package (WH3).
        let bundled = bundled_modules_dir().filter(|b| {
            !system
                .as_deref()
                .is_some_and(|s| crate::registry::is_same_folder(b, s))
        });
        Self::load_places(
            bundled.as_deref(),
            system.as_deref(),
            &SystemPackaged::in_places(places),
        )
    }

    /// Like [`Self::in_places`], but the bundled modules are read from `dir` (`--check-system --modules DIR`) instead of the folder next
    /// to the binary. The system folder is read as always.
    #[must_use]
    pub fn in_places_with_bundled(places: &SystemPlaces, dir: &Path) -> Self {
        Self::load_places(
            // the word of the person on the command line is meant from where they stand: made absolute here, once
            Some(&std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf())),
            places.modules().as_deref(),
            &SystemPackaged::in_places(places),
        )
    }

    /// The system places of this view.
    #[must_use]
    pub fn places(&self) -> &SystemPlaces {
        &self.places
    }

    /// Every module the registry took in.
    #[must_use]
    pub fn known(&self) -> &[Known] {
        &self.known
    }

    /// The modules in the order they are started in (each after the modules it `requires`) and what stands in the way ([`order::plan`]).
    #[must_use]
    pub fn start_order(&self) -> (Vec<&Known>, Vec<order::Finding>) {
        let plan = order::plan(&self.planned());
        let known = plan.sequence.iter().filter_map(|n| self.find(n)).collect();
        (known, self.outdated(plan.findings))
    }

    /// Every module with its version and what it needs (the input of [`order::plan`]).
    pub(super) fn planned(&self) -> Vec<order::Planned> {
        self.known
            .iter()
            .map(|k| order::Planned {
                name: k.name.clone(),
                version: k.version.clone(),
                needs: order::needs_in(k.catalog().as_ref()).map_err(str::to_owned),
            })
            .collect()
    }

    /// `(module, raw key)` of the commands left out because the contract list of this host does not know the capability.
    #[must_use]
    pub fn skipped(&self) -> &[(String, String)] {
        self.registry.skipped()
    }

    /// The module folders the registry refused, with the reasons (an empty name: a folder that could not be read at all).
    #[must_use]
    pub fn refused(&self) -> &[(String, Vec<Refusal>)] {
        &self.refused
    }

    /// What the registry said about a folder: a missing folder is fine (nothing brought), every other error and every refused module
    /// is kept and written to stderr, never thrown away.
    fn report(&mut self, dir: &Path, got: std::io::Result<Vec<(String, Vec<Refusal>)>>) {
        match got {
            Ok(refused) => {
                for (module, why) in &refused {
                    for r in why {
                        eprintln!(
                            "fs-starter: module {module:?} in {:?}: {r}",
                            dir.to_string_lossy()
                        );
                    }
                }
                self.refused.extend(refused);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                eprintln!(
                    "fs-starter: modules folder {:?}: {e}",
                    dir.to_string_lossy()
                );
                self.refused.push((
                    String::new(),
                    vec![Refusal::Unreadable(Cause::Folder(e.to_string()))],
                ));
            }
        }
    }

    /// Why the registry refused the module folder `name`, as a cause word and a reason text; `None` when it was not refused.
    #[must_use]
    pub fn refusal(&self, name: &str) -> Option<(&'static str, String)> {
        let (_, why) = self.refused.iter().find(|(m, _)| m == name)?;
        let text = why
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; ");
        let cause = if why.contains(&Refusal::TooOld) {
            "too-old"
        } else if why.contains(&Refusal::Unreadable(Cause::Version)) {
            "version-unreadable"
        } else {
            "refused"
        };
        Some((cause, text))
    }

    fn names(&self) -> BTreeSet<String> {
        self.registry
            .entries()
            .iter()
            .map(|e| e.module.clone())
            .collect()
    }

    fn take(
        &mut self,
        before: &BTreeSet<String>,
        home: impl Fn(&str) -> Option<Arc<dyn ModuleHome>>,
    ) {
        for name in self.names().difference(before) {
            let have = self.registry.entries().iter().find(|e| &e.module == name);
            if let Some((Ok(v), Some(contract))) =
                have.map(|e| (version(&e.version), e.contract_version.clone()))
                && let Some(home) = home(name)
            {
                self.known.push(Known {
                    name: name.clone(),
                    version: v,
                    contract_version: contract,
                    home,
                });
            }
        }
    }

    /// `dir` if it is absolute. A relative place would be read from wherever the person stands: it is refused and said.
    fn rooted<'a>(&mut self, dir: Option<&'a Path>) -> Option<&'a Path> {
        let dir = dir?;
        if dir.is_absolute() {
            return Some(dir);
        }
        eprintln!(
            "fs-starter: modules folder {:?}: not an absolute path",
            dir.to_string_lossy()
        );
        self.refused.push((
            String::new(),
            vec![Refusal::Unreadable(Cause::Folder(
                "not absolute".to_owned(),
            ))],
        ));
        None
    }

    /// The module that serves the contract `name`.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&Known> {
        self.known.iter().find(|k| k.name == name)
    }

    /// The commands of the module `name` (its own name space).
    pub fn commands<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Entry> {
        self.registry
            .entries()
            .iter()
            .filter(move |e| e.module == name)
    }
}

/// The home of a module in the folder `root/name`.
fn in_root(root: &Path, name: &str, packaged: bool) -> Option<Arc<dyn ModuleHome>> {
    let home = FolderHome::new(root.join(name), packaged)?;
    Some(Arc::new(home))
}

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
        let home = Arc::new(FolderHome::new(folder.into(), packaged)?);
        Some(Self {
            name: name.into(),
            version,
            contract_version,
            home,
        })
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
    pub(super) fn catalog(&self) -> Arc<dyn ModuleCatalog> {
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
    /// A cause word: `no-service`, `symlink`, `not-a-file`, `not-system`.
    pub fn service(&self) -> Result<PathBuf, &'static str> {
        self.service_with(fs_starter::EXE_SUFFIX)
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

#[cfg(feature = "linked")]
#[path = "known_compiled.rs"]
mod compiled;

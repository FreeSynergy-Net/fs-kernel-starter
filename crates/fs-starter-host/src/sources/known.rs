//! The modules the host may bind (plan section 4, border 1): only what the registry took in. Bundled = the folder `modules/` next to
//! the binary; loaded later = only the system folder of the package manager, through the verifier `SystemPackaged` (it refuses all else).
//! `--modules DIR` never gets here: it is a word of `--list-commands` only.
//!
//! Pattern: Registry view (the registry decides; this lists who brought which module and where its folder is).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use fs_starter::{SERVICE_STEM, SystemPlaces, bundled_modules_dir};

use super::catalog::{FolderCatalog, ModuleCatalog};
use super::order;
use super::range::{Version, version};
use crate::registry::{Entry, Refusal, Registry, SystemPackaged};

/// A module the registry knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    /// The name of the module = its contract = the name of its folder.
    pub name: String,
    /// The version of its catalog (`commands.json`).
    pub version: Version,
    /// The folder of the module.
    pub folder: PathBuf,
    /// Brought by the package manager (checked as system place); else bundled with the binary.
    pub packaged: bool,
}

/// The modules and their commands.
#[derive(Clone, Debug)]
pub struct Modules {
    /// The system places this view was read from (a packaged service FILE is still checked against the standard ones, [`Known::service`]).
    places: SystemPlaces,
    registry: Registry,
    known: Vec<Known>,
    /// The catalogs that are not in a folder, by module name (compiled into this program).
    compiled: BTreeMap<String, Arc<dyn ModuleCatalog>>,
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
            compiled: BTreeMap::new(),
            refused: Vec::new(),
        };
        if let Some(bundled) = bundled {
            let before = me.names();
            let got = me.registry.load_bundled(bundled);
            me.report(bundled, got);
            me.take(&before, bundled, false);
        }
        if let Some(system) = system {
            let before = me.names();
            let got = me.registry.load_packages(system, verifier);
            me.report(system, got);
            me.take(&before, system, true);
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
            Some(dir),
            places.modules().as_deref(),
            &SystemPackaged::in_places(places),
        )
    }

    /// The catalog of `known`: compiled in, else the one of its folder.
    pub(super) fn catalog(&self, known: &Known) -> Arc<dyn ModuleCatalog> {
        match self.compiled.get(&known.name) {
            Some(catalog) => Arc::clone(catalog),
            None => Arc::new(FolderCatalog(known.folder.clone())),
        }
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
        (known, plan.findings)
    }

    /// Every module with its version and what it needs (the input of [`order::plan`]).
    pub(super) fn planned(&self) -> Vec<order::Planned> {
        self.known
            .iter()
            .map(|k| order::Planned {
                name: k.name.clone(),
                version: k.version.clone(),
                needs: order::needs_in(self.catalog(k).as_ref()).map_err(str::to_owned),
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
                    vec![Refusal::Unreadable(format!("folder: {e}"))],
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
        let cause = if why.contains(&Refusal::Unreadable("version".to_owned())) {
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

    fn take(&mut self, before: &BTreeSet<String>, root: &Path, packaged: bool) {
        for name in self.names().difference(before) {
            let have = self.registry.entries().iter().find(|e| &e.module == name);
            if let Some(v) = have.and_then(|e| version(&e.version).ok()) {
                self.known.push(Known {
                    name: name.clone(),
                    version: v,
                    folder: root.join(name),
                    packaged,
                });
            }
        }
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

impl Known {
    /// The program file of the service: `<folder>/service[.exe]` (`program_file`), never found through PATH or a word of a description. A plain file, no
    /// link on the way; a packaged module also has to pass the system check (owner, not writable by others) for the file itself.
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
        if fs_starter::is_ambiguous(&self.folder, SERVICE_STEM, suffix) {
            return Err("ambiguous-service");
        }
        let file = fs_starter::program_file_with(&self.folder, SERVICE_STEM, suffix);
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

#[cfg(feature = "linked")]
#[path = "known_compiled.rs"]
mod compiled;

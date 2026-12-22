//! The way `linked`: the modules are compiled into this program and live on one module thread of it. This file names NO module: it
//! is handed the makers by the composition root, and everything it knows of a module (name, version, forms, commands) comes from the
//! catalog the maker carries, through the same registry and the same readers as a module folder.
//!
//! Pattern: Strategy (`Way<Arc<Hold>>`, registered under `linked`, cargo feature `linked`) + Lazy Initialization (`hold_linked`
//! makes all modules once, at the first opening) + Adapter (a maker's catalog as [`ModuleCatalog`]).
//!
//! SECURITY: every holder of a linked handle IS the person who runs this program. The handles never leave this module and the
//! host's own handle table ([`super::part`]): [`LinkedModules`] has no method that gives one out. The host serves the person's
//! window only; its MCP entry is off. No AI front, no MCP and no run may ever be built over these handles: until a bot or a run
//! has a linked connection of its own they reach a module over its socket.

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use fs_components_mf2::{DateData, LoadError, PackageFiles, PackedBytes};
use fs_forms_run::{Coded, ModuleWords};
use fs_kernel_interfaces::module::{Actor, Refusal};
use fs_kernel_interfaces::object::{Keyed, LINKED, Registry, Reply, Way};
use fs_rpc::{
    CatalogFile, Composition, FixedActor, Hold, Job, Maker, OnAttach, hold_linked, own_user_id,
};
use fs_starter::SystemPlaces;
use fs_kernel_types::describe::TypeRegistry;
use tokio::task::AbortHandle;

use super::catalog::{ModuleCatalog, ModuleSource};
use super::known::Modules;
use super::level::with_history;
use super::opening::{Opening, locked};
use super::service::{UNREACHABLE, cause};
use super::watch::Attach;
use super::{types, words};
use crate::registry::read::MAX_BYTES;

type Holds = BTreeMap<String, Arc<Hold>>;

/// The modules linked into this program: the makers, and after the first opening their handles. Dropping the last owner ends the
/// modules (their writes under way are waited for).
pub struct LinkedModules {
    makers: Arc<Registry<dyn Maker>>,
    waiting: Mutex<Option<Composition>>,
    held: OnceLock<Result<Holds, String>>,
    /// The task per part that keeps the watches of the window alive.
    watching: Mutex<BTreeMap<String, AbortHandle>>,
}

impl LinkedModules {
    /// `owner_from`: the provider id of the module that is the source of persons; `places`: the data folder of the module with this
    /// provider id; `makers`: the modules. The window's link to each module is named: it is the person who runs this process, under
    /// their system id. Nothing else is named, so the root makes nothing else a person.
    ///
    /// # Errors
    /// The system does not say who runs this process.
    pub fn new(
        owner_from: impl Into<String>,
        places: impl Fn(&str) -> PathBuf + Send + 'static,
        makers: Registry<dyn Maker>,
    ) -> io::Result<Self> {
        let me = own_user_id()
            .ok_or_else(|| io::Error::other("the system does not say who runs this process"))?;
        let mut composition = Composition::new(owner_from, places).as_os_user(me);
        // The handle of each module is the window's link to it and stays in the host: these links, and no other, are the person.
        // A fixed answer, as fs-rpc says for a program of one person: a module also asks it about itself (the source of persons
        // does before it bears "me"), and no socket leads to these doors.
        for maker in makers.iter() {
            composition = composition.with_link_actor(maker.key(), FixedActor(Actor::Person));
        }
        Ok(Self {
            makers: Arc::new(makers),
            waiting: Mutex::new(Some(composition)),
            held: OnceLock::new(),
            watching: Mutex::default(),
        })
    }

    /// The window of this program is attested by the starter as `attested` (only `Attested::Program`; fs-rpc refuses another kind at
    /// the first opening). Told before the modules are made; after the first opening the composition is spent and nothing changes.
    pub(crate) fn tell_window(&self, attested: fs_rpc::Attested) {
        let mut waiting = locked(&self.waiting);
        if let Some(composition) = waiting.take() {
            *waiting = Some(composition.with_window_attested(attested));
        }
    }

    /// Whether a maker for `part` is linked in.
    pub(super) fn has(&self, part: &str) -> bool {
        self.makers.get(part).is_some()
    }

    /// The handle of `part`. All modules are made at the first call; a failed start stays failed.
    fn handle(&self, part: &str) -> Result<Arc<Hold>, String> {
        let held = self.held.get_or_init(|| {
            let composition = locked(&self.waiting).take().ok_or("already-started")?;
            hold_linked(composition, Arc::clone(&self.makers))
                .map(|holds| holds.into_iter().map(|(k, h)| (k, Arc::new(h))).collect())
                .map_err(|e| e.to_string())
        });
        match held {
            Ok(holds) => holds.get(part).cloned().ok_or_else(|| "no-maker".into()),
            Err(why) => Err(why.clone()),
        }
    }

    /// What a socket connection does when it is attached (introduce and watch), done on the one connection of the module. The
    /// watches of an earlier opening of the part end.
    fn greet(&self, part: &str, hold: &Hold, attach: Attach, limit: Duration) -> io::Result<()> {
        let job: Job<Option<AbortHandle>> = Box::new(move |client| {
            Box::pin(async move {
                if !with_history(client.clone()).await {
                    return Ok(None);
                }
                let watches = attach.attach(client).await?;
                let keep = tokio::task::spawn_local(async move {
                    let _watches = watches;
                    std::future::pending::<()>().await;
                });
                Ok(Some(keep.abort_handle()))
            })
        });
        if let Some(new) = hold.call(job, limit)?
            && let Some(old) = locked(&self.watching).insert(part.to_owned(), new)
        {
            old.abort();
        }
        Ok(())
    }
}

impl Drop for LinkedModules {
    fn drop(&mut self) {
        for task in locked(&self.watching).values() {
            task.abort();
        }
    }
}

impl std::fmt::Debug for LinkedModules {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LinkedModules").finish_non_exhaustive()
    }
}

impl ModuleSource for LinkedModules {
    /// The modules of the makers, by their compiled-in `commands.json`: nothing is read from any folder.
    fn modules(&self, places: &SystemPlaces) -> Modules {
        Modules::compiled(
            places,
            self.makers.iter().map(|m| {
                let catalog: Arc<dyn ModuleCatalog> = Arc::new(Compiled(m.catalog()));
                (m.key().to_owned(), catalog)
            }),
        )
    }
}

/// The catalog a maker carries, held to the size border of a catalog file.
#[derive(Debug)]
struct Compiled(&'static [CatalogFile]);

impl Compiled {
    fn bytes(&self, name: &str) -> Result<Option<&'static [u8]>, &'static str> {
        match self.0.iter().find(|f| f.name == name) {
            Some(f) if f.bytes.len() as u64 > MAX_BYTES => Err("too-large"),
            found => Ok(found.map(|f| f.bytes)),
        }
    }
}

impl ModuleCatalog for Compiled {
    fn text(&self, name: &str) -> Result<Option<String>, &'static str> {
        self.bytes(name)?
            .map(|b| String::from_utf8(b.to_vec()).map_err(|_| "read-failed"))
            .transpose()
    }

    fn types(&self) -> Result<Option<TypeRegistry>, types::Broken> {
        match self.bytes("types.bin") {
            Ok(bytes) => bytes.map(types::parse).transpose(),
            Err(cause) => Err(types::Broken {
                cause,
                reason: String::new(),
            }),
        }
    }

    fn texts(&self) -> Option<Arc<dyn words::TextFiles>> {
        let files: Vec<(&'static str, &'static [u8])> = self
            .0
            .iter()
            .filter(|f| is_text_file(f.name))
            .map(|f| (f.name, f.bytes))
            .collect();
        (!files.is_empty()).then(|| Arc::new(CompiledTexts(files)) as Arc<dyn words::TextFiles>)
    }

    fn words(&self, module: &str, dates: &Arc<dyn DateData>) -> Option<Arc<dyn ModuleWords>> {
        words::PackedWords::from_files(self.texts()?, Arc::clone(dates), module)
    }
}

/// A file of a packed texts package, by the ending the packer gives it.
fn is_text_file(name: &str) -> bool {
    [".mf2m", ".mf2b"].iter().any(|end| name.ends_with(end))
}

/// The texts files of a compiled catalog, as the package the loader reads.
struct CompiledTexts(Vec<(&'static str, &'static [u8])>);

impl PackageFiles for CompiledTexts {
    fn names(&self) -> Result<Vec<String>, LoadError> {
        PackedBytes::new(&self.0).names()
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, LoadError> {
        PackedBytes::new(&self.0).read(name)
    }
}

pub(super) struct LinkedWay {
    pub linked: Arc<LinkedModules>,
    pub opening: Arc<Opening>,
    pub limit: Duration,
}

impl LinkedWay {
    fn reach(&self, part: &str) -> Result<Arc<Hold>, Coded> {
        let failed = |why: &str| cause(UNREACHABLE, part, "linked-start").with("reason", why);
        let hold = self.linked.handle(part).map_err(|why| failed(&why))?;
        let wish = locked(&self.opening.wishes).remove(part);
        if let Some(attach) = wish.and_then(|w| w.attach) {
            self.linked
                .greet(part, &hold, attach, self.limit)
                .map_err(|e| failed(&e.to_string()))?;
        }
        Ok(hold)
    }
}

impl Keyed for LinkedWay {
    fn key(&self) -> &str {
        LINKED
    }
}

impl Way<Arc<Hold>> for LinkedWay {
    fn open<'a>(&'a self, part: &'a str) -> Reply<'a, Box<Arc<Hold>>> {
        Box::pin(async move {
            self.reach(part).map(Box::new).map_err(|code| {
                let no = Refusal::from_wire(&code.code, 502, part, None);
                locked(&self.opening.failed).insert(part.to_owned(), code);
                no
            })
        })
    }
}

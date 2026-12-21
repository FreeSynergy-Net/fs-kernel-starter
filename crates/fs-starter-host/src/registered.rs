//! What the composition root of a binary registers beside the ways: the objects that only a build with module processes, an updatable
//! file or a settings service needs. The host asks the object it was handed and knows nothing about the build; whatever is not
//! registered is the object that does nothing, so a build leaves a part out by not naming it. The one exception is the check of module
//! services: it is a security check, so it is there unless a root names [`UncheckedServices`] itself.
//!
//! Pattern: Strategy objects handed down by the Composition Root, each with a Null Object.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use fs_components_styles::theme_registry::ThemeRegistry;
use fs_forms_run::Coded;
use fs_settings::ProgramName;
use fs_starter::{StartHook, SystemPlaces};
use futures::future::{LocalBoxFuture, ready};

use crate::first_start::Seat;
use crate::look::Wanted;
use crate::shell::NoopHook;
use crate::sources::{InstalledFolders, Known, ModuleSource, ReplacedServices};

/// Strategy: whether the process that listens on the socket of a module may be used. Default: [`ReplacedServices`]; Null Object:
/// [`UncheckedServices`], only for a root that names it.
pub trait ServiceCheck: Send + Sync {
    /// Before a module is used: a service that must give way to the `installed` file is ended within `limit`.
    fn renew<'a>(
        &'a self,
        known: &'a Known,
        installed: &'a Path,
        socket: &'a Path,
        limit: Duration,
    ) -> LocalBoxFuture<'a, Result<(), Coded>>;

    /// On every new connection: whether the listening program may be used at all; nothing is ended.
    fn admit<'a>(
        &'a self,
        known: &'a Known,
        installed: &'a Path,
        socket: &'a Path,
    ) -> LocalBoxFuture<'a, Result<(), Coded>>;
}

/// Nothing is looked at.
#[derive(Clone, Copy, Debug, Default)]
pub struct UncheckedServices;

impl ServiceCheck for UncheckedServices {
    fn renew<'a>(
        &'a self,
        _: &'a Known,
        _: &'a Path,
        _: &'a Path,
        _: Duration,
    ) -> LocalBoxFuture<'a, Result<(), Coded>> {
        Box::pin(ready(Ok(())))
    }

    fn admit<'a>(
        &'a self,
        _: &'a Known,
        _: &'a Path,
        _: &'a Path,
    ) -> LocalBoxFuture<'a, Result<(), Coded>> {
        Box::pin(ready(Ok(())))
    }
}

/// Strategy: who holds what a one-time run started until the run is done. A guard ends its service when it is dropped. Null Object:
/// [`KeepsNothing`].
pub trait Keeper: Send + Sync {
    /// Take the guard.
    fn keep(&self, guard: Box<dyn Send>);
    /// Drop every kept guard, the one taken last first.
    fn end_all(&self);
}

/// A guard is dropped at once.
#[derive(Clone, Copy, Debug, Default)]
pub struct KeepsNothing;

impl Keeper for KeepsNothing {
    fn keep(&self, guard: Box<dyn Send>) {
        drop(guard);
    }
    fn end_all(&self) {}
}

/// Abstract Factory: what runs around the window of a program. Null Object: [`Unwatched`].
pub trait RunWatch: Send + Sync {
    /// The hook of one window of `program`.
    fn hook(
        &self,
        program: &str,
        instance: Option<u8>,
        places: &SystemPlaces,
    ) -> Box<dyn StartHook>;

    /// The line that says the watch is there; `None`: there is none to say.
    fn note(&self) -> Option<&'static str>;
}

/// No window is watched.
#[derive(Clone, Copy, Debug, Default)]
pub struct Unwatched;

impl RunWatch for Unwatched {
    fn hook(&self, _: &str, _: Option<u8>, _: &SystemPlaces) -> Box<dyn StartHook> {
        Box::new(NoopHook)
    }
    fn note(&self) -> Option<&'static str> {
        None
    }
}

/// Strategy: what the host reads from the settings at the start of a window (and starts for it). Null Object: [`NoSettings`].
pub trait SettingsStart: Send + Sync {
    /// The line to say about `fs.open.when-open` for `program`, if there is one.
    fn open_line(&self, program: &str) -> Option<String>;

    /// The look asked for: the word of the start and the settings of `program`; the second value is the line to say.
    fn wanted(
        &self,
        word: Option<String>,
        program: &ProgramName,
        registry: &dyn ThemeRegistry,
    ) -> (Wanted, Option<String>);

    /// [`Self::wanted`] with `installed`, the frontend ids the program's package names (and its old ids), as the offer list of
    /// `fs.shell.frontend` in the settings that are opened: a stored choice of one of them is then a value of the list.
    fn wanted_among(
        &self,
        word: Option<String>,
        program: &ProgramName,
        _installed: &[String],
        registry: &dyn ThemeRegistry,
    ) -> (Wanted, Option<String>) {
        self.wanted(word, program, registry)
    }

    /// The frontend the person chose for `program` (`fs.shell.frontend`), as text; `installed` are the ids the value may hold (the
    /// frontends of the program, and its old ids). `None`: nobody chose, or there is no service to ask (the default holds: no choice).
    fn frontend(&self, _program: &ProgramName, _installed: &[String]) -> Option<String> {
        None
    }
}

/// No settings are read: only the word of the start counts.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoSettings;

impl SettingsStart for NoSettings {
    fn open_line(&self, _: &str) -> Option<String> {
        None
    }
    fn wanted(
        &self,
        word: Option<String>,
        _: &ProgramName,
        _: &dyn ThemeRegistry,
    ) -> (Wanted, Option<String>) {
        (
            Wanted {
                word,
                ..Wanted::default()
            },
            None,
        )
    }
}

/// The registered objects of one build. [`Self::default`] has the check of module services and nothing else; the composition root
/// names what its build needs.
#[derive(Clone)]
pub struct Registered {
    pub(crate) services: Arc<dyn ServiceCheck>,
    pub(crate) keeper: Arc<dyn Keeper>,
    pub(crate) watch: Arc<dyn RunWatch>,
    pub(crate) settings: Arc<dyn SettingsStart>,
    pub(crate) modules: Arc<dyn ModuleSource>,
    pub(crate) seat: Seat,
    #[cfg(feature = "linked")]
    pub(crate) linked: Option<Arc<crate::sources::LinkedModules>>,
}

impl Default for Registered {
    fn default() -> Self {
        Self {
            services: Arc::new(ReplacedServices),
            keeper: Arc::new(KeepsNothing),
            watch: Arc::new(Unwatched),
            settings: Arc::new(NoSettings),
            modules: Arc::new(InstalledFolders),
            seat: Seat::Unnamed,
            #[cfg(feature = "linked")]
            linked: None,
        }
    }
}

impl Registered {
    /// Register the check of module services.
    #[must_use]
    pub fn services(mut self, check: impl ServiceCheck + 'static) -> Self {
        self.services = Arc::new(check);
        self
    }

    /// Register who keeps what a one-time run started.
    #[must_use]
    pub fn keeper(mut self, keeper: impl Keeper + 'static) -> Self {
        self.keeper = Arc::new(keeper);
        self
    }

    /// Register what runs around a window.
    #[must_use]
    pub fn watch(mut self, watch: impl RunWatch + 'static) -> Self {
        self.watch = Arc::new(watch);
        self
    }

    /// Register the modules linked into this program: the way `linked` is handed their makers, and the modules the host knows are
    /// theirs (the folders of installed modules are not read).
    #[cfg(feature = "linked")]
    #[must_use]
    pub fn linked(mut self, linked: crate::sources::LinkedModules) -> Self {
        let linked = Arc::new(linked);
        self.modules = Arc::clone(&linked) as Arc<dyn ModuleSource>;
        self.linked = Some(linked);
        self
    }

    /// Tell the linked modules (when there are any) what the starter attests about the window: the one connection of the window to
    /// each module carries it (`Composition::with_window_attested`). Nothing is told in a build or start without linked modules.
    #[cfg_attr(
        not(feature = "linked"),
        allow(clippy::unused_self, clippy::needless_pass_by_value)
    )] // without linked modules there is nobody to tell; the signature stays the same for both builds
    pub(crate) fn tell_window(&self, attested: fs_rpc::Attested) {
        #[cfg(feature = "linked")]
        if let Some(linked) = &self.linked {
            linked.tell_window(attested);
        }
        #[cfg(not(feature = "linked"))]
        let _ = attested;
    }

    /// Test support: attest the window as the installed program `program`, the way the start of an installed program does (the same code
    /// path: `Identity::tell_window` into [`Registered::tell_window`]). Nothing is told for a name that is no program name.
    ///
    /// SECURITY: the feature `test-support` is for tests only and NEVER for a release (it attests a window by name). Only dev-dependencies
    /// switch it on; the gate `crates/fs-starter/tests/test_support_gate.rs` (K1) is red for any other place.
    ///
    /// Pattern: Tell, don't ask (the identity says what it attests; the host only passes it on).
    #[cfg(feature = "test-support")]
    #[must_use]
    pub fn window_attested_as(self, program: &str) -> Self {
        crate::identity::Identity::Installed(program.to_owned())
            .tell_window(|attested| self.tell_window(attested));
        self
    }

    /// Name who sits at this start; only a seat that is named takes the first start of the person (`first_start`).
    #[must_use]
    pub fn seat(mut self, seat: Seat) -> Self {
        self.seat = seat;
        self
    }

    /// Register the start of the settings.
    #[must_use]
    pub fn settings(mut self, settings: impl SettingsStart + 'static) -> Self {
        self.settings = Arc::new(settings);
        self
    }
}

impl std::fmt::Debug for Registered {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Registered").finish_non_exhaustive()
    }
}

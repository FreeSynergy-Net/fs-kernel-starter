//! The port `Sources` of `fs-forms-run` for the modules of the starter: `connect` reads the module (declared forms, pages) and, for a
//! window, then HOLDS it ([`super::held`]). Split from `starter.rs` (the facade) to keep both small.
//!
//! Pattern: Adapter (the port `Sources`) over the facade `StarterSources`; the hold is in [`HeldRecords`].

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use fs_components_mf2::DateData;
use fs_forms_run::{
    ChangeCounter, Coded, Described, FormRecords, Records, SettingsPort, SettingsReach, Sources,
    Unavailable, Want, name_of, session_locale,
};

use super::admission::ModuleName;
use super::entries::{Wanted, select};
use super::fetched::Fetched;
use super::follow::{Wires, idle_at_start, reload_into};
use super::held::{HeldRecords, attach_of};
use super::installer_actions::HostActions;
use super::known_versions::TOO_OLD;
use super::level::{self, HISTORY_FROM};
use super::links::Held;
use super::opening::{Say, Wish};
use super::outdated::OUTDATED;
use super::outdated_words;
use super::providers::NOT_DECLARED;
use super::ready_refresh::Subscriber;
use super::session::Session;
use super::starter::{StarterSources, line, read_lines};
use super::watch::Identity;
use super::writer::ModuleWriter;
use crate::slots;

/// The windows of this process, counted: the second part of the instance of `introduce` (process id + window).
static WINDOWS: AtomicU32 = AtomicU32::new(0);

impl StarterSources {
    /// [`Sources::connect`] with the words of the hold (`fs-starter: hold module=M attached` ...) given to `say` instead of stderr.
    ///
    /// Like `connect` it blocks (the hold, then the read over it: both within the budget `limits.time`), so a window calls it off its drawing
    /// thread, and it never sets longer waits for the hold.
    ///
    /// # Errors
    /// The codes of [`Self::declared`], of the read, and `host-notice-data-unreachable` (cause `hold`).
    pub fn connect_saying(
        &self,
        range: &str,
        say: impl Fn(String) + Send + 'static,
    ) -> Result<Arc<dyn Records>, Coded> {
        self.connect_held(range, say)
            .map(|held| Arc::new(held) as Arc<dyn Records>)
    }

    /// [`Self::connect_saying`] as the concrete [`HeldRecords`]: what the window draws from, plus the commands of the host itself
    /// (`answer_app`) and the writer.
    ///
    /// # Errors
    /// As [`Self::connect_saying`].
    pub fn connect_held(
        &self,
        range: &str,
        say: impl Fn(String) + Send + 'static,
    ) -> Result<HeldRecords, Coded> {
        self.connect_for(range, &[], say)
    }

    /// [`Self::connect_held`] for the sources a layout names: each `(number, type, scope)` reads the entries of `forms.json` of that
    /// type, in its scope, and the rows come back numbered with that source (an entry no source asks for is not read). Without
    /// sources (or a source without a type) the stop-gap of [`select`] applies: a form of several types is read for the primary type only.
    ///
    /// # Errors
    /// As [`Self::connect_saying`].
    pub fn connect_for(
        &self,
        range: &str,
        wanted: &[Wanted],
        say: impl Fn(String) + Send + 'static,
    ) -> Result<HeldRecords, Coded> {
        let me = identity(self.program.as_deref(), self.slot);
        self.connect_with(range, wanted, Vec::new(), me, say)
    }

    /// [`Self::connect_for`] with the `wants` the records follow, as the window `me` (one identity for all modules of a window).
    pub(super) fn connect_with(
        &self,
        range: &str,
        wanted: &[Wanted],
        wants: Vec<Want>,
        me: Identity,
        say: impl Fn(String) + Send + 'static,
    ) -> Result<HeldRecords, Coded> {
        // a source that is not there is said on stderr too (the window shows it as a notice): never silent
        let said = |code: Coded| {
            eprintln!("fs-starter: {}", line(&code));
            code
        };
        let (known, entries) = self.declared_entries(range).map_err(said)?;
        let mut start = self.open_needs(&known.name).map_err(said)?;
        let chosen = select(&entries, wanted);
        chosen.say(&known.name);
        let unserved = chosen.problems;
        // a source that reads nothing yet (a template with nothing chosen) is not read: `""` would read everything
        let wires = Wires::new(chosen.wires, idle_at_start(&wants)).following(&wants);
        let forms = wires.snapshot();
        // every run holds its module (a window until it is dropped; the module ends by itself after its idle time), and reads over
        // that handle. From level 2 on the connection also introduces `me` and watches, so its writes are in the history
        // (`app.undo`). A one-time run's handle carries the guard that ends the service this run started.
        let counter = ChangeCounter::new();
        let wish = Wish {
            attach: Some(attach_of(&known.name, me.clone(), &forms, &counter)),
            say: Some(shared(say)),
        };
        let part = self.open_module(&start, &known.name, wish).map_err(said)?;
        let began = std::time::Instant::now();
        let Fetched {
            mut records,
            levels,
            standing,
        } = self.read_level(&part, known, &forms).map_err(said)?;
        // a source that could not be placed or read is a problem of that source, shown by the window (never a silent empty block)
        let first = wanted.first().map_or(0, |w| w.n);
        records
            .problems
            .extend(start.notices.drain(..).map(|c| (first, c)));
        records.problems.extend(unserved);
        // what was read, never silent: an empty picture can be told from a service that gave nothing
        for line in read_lines(known.name.as_str(), &records, began.elapsed()) {
            eprintln!("{line}");
        }
        // the ONE line of the negotiated level (the service says its own; the host works with min(level, its own))
        eprintln!("{}", level::line(&known.name, levels.service, levels.used));
        let session = (levels.used >= HISTORY_FROM).then(|| {
            let part = Arc::clone(&part);
            let session = Session::new(part, &known.name, me, self.limits.time, counter.clone());
            Arc::new(session)
        });
        let held = match &session {
            Some(s) => Held::Session(Arc::clone(s)),
            None => Held::Plain(Arc::clone(&part)),
        };
        start.links.put(&known.name, held);
        // a gesture of the window goes back to this module through the port `Writer`, over the same handle
        let writer = Arc::new(ModuleWriter::new(
            self.clone(),
            &known.name,
            wires.clone(),
            part,
            session,
        ));
        // the module waits for its owner: the page is the empty one, and the window is told when the module answers (`ready_refresh.rs`):
        // its forms are read again into the records of the window, then counted and woken
        if standing.is_waiting() {
            let (w, fresh, stale) = (
                Arc::clone(&writer) as Arc<dyn fs_forms_run::Writer>,
                Arc::clone(&records.fresh),
                Arc::clone(&records.stale),
            );
            let refresh = Arc::new(move || {
                reload_into(Some(&*w), &fresh, &stale);
            });
            self.until_ready(known, &forms, Some(Subscriber::of(&counter, refresh)));
        }
        Ok(HeldRecords::new(
            FormRecords {
                writer: Some(writer),
                ..records
            },
            &known.name,
            start.links,
        )
        .counting(counter)
        .following(wants, wires))
    }
}

impl Sources for StarterSources {
    /// The components the windows draw with: the registry this composition root holds (`components.rs`), never a global.
    fn components(&self) -> fs_forms_run::Components {
        self.components.clone()
    }

    /// The calendar names: the packages below `SHARE_DIR` (`dates.rs`), the language of the session; neutral and ONE line when missing.
    fn dates(&self) -> Arc<dyn DateData> {
        self.dates_for(&session_locale(), |line| eprintln!("{line}"))
    }

    /// How far a window of its own reaches (W-3 F1): the grant of this window (`settings.rs`), never the description.
    fn window_settings_reach(&self) -> SettingsReach {
        self.settings.window_reach()
    }

    /// The actions on a referred record (the catalog's `package`): the owner's commands on the person's seat, and "Open".
    fn referenced_actions(&self) -> Arc<dyn fs_forms_run::ReferencedActions> {
        Arc::new(HostActions::new(self.clone()))
    }

    /// Program > Settings: what `settings_port.rs` bound for this window (Adapter), else the line stays locked.
    fn settings_port(&self) -> Option<Arc<dyn SettingsPort>> {
        self.settings_port
            .clone()
            .map(|p| p as Arc<dyn SettingsPort>)
    }

    /// The sources of a layout: one part per module they name, as one [`Records`] (`providers.rs`). Every source brings its number,
    /// type and scope, so each read is numbered and scoped for ITS source. Only a module the description declares is connected.
    fn connect_wanted(
        &self,
        wants: &[Want],
        _: Option<&Path>,
        _: &Path,
    ) -> Result<Arc<dyn Records>, Coded> {
        self.window_of(wants, &identity(self.program.as_deref(), self.slot))
    }

    /// `--sample-data`: the sources are made from the description itself and held in this process ([`super::sample`]); no module is
    /// looked up, no service is started, no socket is touched.
    fn connect_sample(
        &self,
        wants: &[Want],
        described: &Described<'_>,
        _: Option<&Path>,
        _: &Path,
    ) -> Result<Arc<dyn Records>, Coded> {
        super::sample::connect(self, *described, wants).map(|held| held as Arc<dyn Records>)
    }

    /// The `socket` of the command line is NOT used: a module is reached only on its own socket (border 4).
    fn connect(&self, range: &str, _: Option<&Path>, _: &Path) -> Result<Arc<dyn Records>, Coded> {
        let module = ModuleName::of_range(range);
        if self.admits(&module, &module).is_none() {
            return Err(Coded::new(NOT_DECLARED).with("contract", module.as_str()));
        }
        let held = self.connect_saying(range, |line| eprintln!("{line}"));
        self.told(name_of(range), held)
    }
}

impl StarterSources {
    /// A module that is too old, and the old service that could not be ended, are said as a sentence for people: records that are not there and say why
    /// (`Unavailable`), because the window has no words of its own for this code. Every other answer is passed on.
    pub(super) fn told(
        &self,
        module: &str,
        got: Result<Arc<dyn Records>, Coded>,
    ) -> Result<Arc<dyn Records>, Coded> {
        match got {
            Err(code) if code.code == TOO_OLD => {
                let said = outdated_words::module_too_old(module, &session_locale());
                Ok(Arc::new(Unavailable(said)))
            }
            Err(code) if code.code == OUTDATED => {
                let program = self.program.as_deref().unwrap_or(module);
                // a replaced service that stays alive and was not ended: the sentence names its process id
                let pid = code
                    .params
                    .iter()
                    .find(|(k, _)| k == "pid")
                    .map(|(_, v)| v.as_str());
                let said = match pid {
                    Some(pid) => outdated_words::stuck(program, pid, &session_locale()),
                    None => outdated_words::sentence(program, &session_locale()),
                };
                Ok(Arc::new(Unavailable(said)))
            }
            other => other,
        }
    }
}

/// The lines of a hold as a value every opening of the part can use.
fn shared(say: impl Fn(String) + Send + 'static) -> Say {
    let say = Mutex::new(say);
    Arc::new(move |line| (say.lock().unwrap_or_else(PoisonError::into_inner))(line))
}

/// Who a window says it is: the program (or `fs-starter`) and `<program>#<k>` for a numbered window, else process id and counter.
pub(super) fn identity(program: Option<&str>, slot: Option<u8>) -> Identity {
    let program = program.unwrap_or("fs-starter").to_owned();
    let instance = match slot {
        Some(k) => slots::label(&program, k),
        None => format!(
            "{}/{}",
            std::process::id(),
            WINDOWS.fetch_add(1, Ordering::SeqCst) + 1
        ),
    };
    Identity { program, instance }
}

#[cfg(test)]
mod tests {
    use super::identity;

    #[test]
    fn a_numbered_window_says_program_and_number() {
        let me = identity(Some("tasks"), Some(3));
        assert_eq!(
            (me.program.as_str(), me.instance.as_str()),
            ("tasks", "tasks#3")
        );
        assert!(!identity(Some("tasks"), None).instance.contains('#'));
    }
}

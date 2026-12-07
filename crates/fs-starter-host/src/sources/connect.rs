//! The port `Sources` of `fs-forms-run` for the modules of the starter: `connect` reads the module (declared forms, pages) and, for a
//! window, then HOLDS it ([`super::held`]). Split from `starter.rs` (the facade) to keep both small.
//!
//! Pattern: Adapter (the port `Sources`) over the facade `StarterSources`; the hold is in [`HeldRecords`].

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use fs_components_form::page_scope::NoScope;
use fs_components_mf2::DateData;
use fs_forms_run::{
    Coded, Described, FormRecords, Records, SettingsPort, Sources, Unavailable, Want, name_of,
    session_locale,
};

use super::end::EndOnDrop;
use super::entries::{Wanted, select};
use super::follow::{Wires, idle_at_start};
use super::held::{Held, HeldRecords, Wish, hold_module};
use super::level;
use super::outdated::OUTDATED;
use super::outdated_words;
use super::service::socket_of;
use super::starter::{StarterSources, line, read_lines};
use super::watch::Identity;
use super::writer::ModuleWriter;
use crate::slots;

/// The windows of this process, counted: the second part of the instance of `introduce` (process id + window).
static WINDOWS: AtomicU32 = AtomicU32::new(0);

impl StarterSources {
    /// [`Sources::connect`] with the words of the hold (`fs-starter: hold module=M attached` ...) given to `say` instead of stderr.
    ///
    /// Like `connect` it blocks (the read, then the hold: both within the budget `limits.time`), so a window calls it off its drawing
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
        self.connect_with(range, wanted, Vec::new(), Vec::new(), say)
    }

    /// [`Self::connect_for`] with `foreign`: sources the caller already set aside (another module), put in the `problems` of the records.
    fn connect_with(
        &self,
        range: &str,
        wanted: &[Wanted],
        foreign: Vec<(u32, Coded)>,
        wants: Vec<Want>,
        say: impl Fn(String) + Send + 'static,
    ) -> Result<HeldRecords, Coded> {
        // a source that is not there is said on stderr too (the window shows it as a notice): never silent
        let said = |code: Coded| {
            eprintln!("fs-starter: {}", line(&code));
            code
        };
        let (known, entries) = self.declared_entries(range).map_err(said)?;
        // the modules this one needs come up FIRST, each after the modules it needs (`requires`); a need that cannot be met is a notice
        let (needs, needed) = self.bring_up_needs(&known.name);
        // a needed module that is stuck on its old service stops the window like its own would
        if let Some(old) = needed.iter().find(|c| c.code == OUTDATED) {
            return Err(old.clone());
        }
        let chosen = select(&entries, wanted);
        chosen.say(&known.name);
        let unserved = chosen.problems;
        // a source that reads nothing yet (a template with nothing chosen) is not read: `""` would read everything
        let wires = Wires::new(chosen.wires, idle_at_start(&wants)).following(&wants);
        let forms = wires.snapshot();
        let began = std::time::Instant::now();
        // a one-time run reads WITHOUT ending: it holds the module like a window, and the guard ends what it started itself
        let (got, started) = if self.end_started {
            self.read_keeping(known, &forms)
        } else {
            (self.read_level(known, &forms), false)
        };
        let end = started
            .then(|| socket_of(&known.name).ok().map(EndOnDrop::new))
            .flatten();
        let (mut records, levels) = got.map_err(said)?;
        // a source that could not be placed or read is a problem of that source, shown by the window (never a silent empty block)
        records.problems.extend(foreign);
        let first = wanted.first().map_or(0, |w| w.n);
        records
            .problems
            .extend(needed.into_iter().map(|c| (first, c)));
        records.problems.extend(unserved);
        // what was read, never silent: an empty picture can be told from a service that gave nothing
        for line in read_lines(known.name.as_str(), &records, began.elapsed()) {
            eprintln!("{line}");
        }
        // the ONE line of the negotiated level (the service says its own; the host works with min(level, its own))
        eprintln!("{}", level::line(&known.name, levels.service, levels.used));
        // every run holds its module (a window until it is dropped; the module ends by itself after its idle time). At level 2 the run
        // also introduces itself and watches, so its writes are in the history (`app.undo`). A failed hold drops `end` and ends the
        // service this run started.
        let me = identity(self.program.as_deref(), self.slot);
        let wish = Wish {
            level: levels.used,
            forms: &forms,
            me,
        };
        let held = hold_module(known, &self.limits, wish, say).map_err(said)?;
        // a gesture of the window goes back to this module through the port `Writer`
        let session = match &held {
            Held::Session(s) => Some(Arc::clone(s)),
            Held::Plain(_) => None,
        };
        // the writer never ends a service: the hold stands and the guard of the records does it
        let mut sources = self.clone();
        sources.end_started = false;
        let writer = ModuleWriter::new(sources, &known.name, wires.clone(), session);
        Ok(HeldRecords::new(
            FormRecords {
                writer: Some(Arc::new(writer)),
                ..records
            },
            held,
            end,
            needs,
        )
        .following(wants, wires))
    }
}

impl Sources for StarterSources {
    /// The calendar names: the packages below `SHARE_DIR` (`dates.rs`), the language of the session; neutral and ONE line when missing.
    fn dates(&self) -> Arc<dyn DateData> {
        self.dates_for(&session_locale(), |line| eprintln!("{line}"))
    }

    /// Program > Settings: what `settings_port.rs` bound for this window (Adapter), else the line stays locked.
    fn settings_port(&self) -> Option<Arc<dyn SettingsPort>> {
        self.settings_port
            .clone()
            .map(|p| p as Arc<dyn SettingsPort>)
    }

    /// The sources of a layout: the module is the one of the FIRST source (the window draws from one module); every source brings its
    /// number, type and scope, so each read is numbered and scoped for ITS source ([`select`]). A source that names another module is
    /// said and not read (never silent).
    fn connect_wanted(
        &self,
        wants: &[Want],
        _: Option<&Path>,
        _: &Path,
    ) -> Result<Arc<dyn Records>, Coded> {
        let first = wants
            .first()
            .ok_or_else(|| Coded::new("host-notice-source-unknown"))?;
        if let Some(host) = self.settings_for(&first.range) {
            return host.connect(&first.range, None, Path::new(""));
        }
        let module = name_of(&first.range);
        let mut wanted = Vec::new();
        let mut foreign = Vec::new();
        let mut own = Vec::new();
        for w in wants {
            if name_of(&w.range) == module {
                // nothing is chosen yet: a source that follows a choice starts in the scope that makes of it (`Want::scoped`)
                let start = w.scoped(&NoScope);
                wanted.push(Wanted {
                    n: w.n,
                    data_type: w.data_type.clone(),
                    scope: start.scope,
                    forms: w.forms.clone(),
                });
                own.push(w.clone());
            } else {
                foreign.push((
                    w.n,
                    Coded::new("host-notice-source-other-module")
                        .with("source", w.n.to_string())
                        .with("contract", name_of(&w.range)),
                ));
                eprintln!(
                    "fs-starter: forms module={module} source {} names another module ({}); not read",
                    w.n,
                    name_of(&w.range)
                );
            }
        }
        let held = self.connect_with(&first.range, &wanted, foreign, own, |line| {
            eprintln!("{line}");
        });
        self.told(module, held.map(|h| Arc::new(h) as Arc<dyn Records>))
    }

    /// `--sample-data`: the sources are made from the description itself and held in this process ([`super::sample`]); no module is
    /// looked up, no service is started, no socket is touched.
    fn connect_sample(
        &self,
        wants: &[Want],
        described: &Described<'_>,
        socket: Option<&Path>,
        running: &Path,
    ) -> Result<Arc<dyn Records>, Coded> {
        if let Some(host) = wants.first().and_then(|w| self.settings_for(&w.range)) {
            return host.connect_sample(wants, described, socket, running);
        }
        super::sample::connect(self, *described, wants).map(|held| held as Arc<dyn Records>)
    }

    /// The `socket` of the command line is NOT used: a module is reached only on its own socket (border 4).
    fn connect(&self, range: &str, _: Option<&Path>, _: &Path) -> Result<Arc<dyn Records>, Coded> {
        if let Some(host) = self.settings_for(range) {
            return host.connect(range, None, Path::new(""));
        }
        let held = self.connect_saying(range, |line| eprintln!("{line}"));
        self.told(name_of(range), held)
    }
}

impl StarterSources {
    /// The old service that could not be ended is said as a sentence for people: records that are not there and say why
    /// (`Unavailable`), because the window has no words of its own for this code. Every other answer is passed on.
    fn told(
        &self,
        module: &str,
        got: Result<Arc<dyn Records>, Coded>,
    ) -> Result<Arc<dyn Records>, Coded> {
        match got {
            Err(code) if code.code == OUTDATED => {
                let program = self.program.as_deref().unwrap_or(module);
                let said = outdated_words::sentence(program, &session_locale());
                Ok(Arc::new(Unavailable(said)))
            }
            other => other,
        }
    }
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

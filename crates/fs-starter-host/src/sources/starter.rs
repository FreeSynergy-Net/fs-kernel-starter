//! The data sources of the host: the adapter `Sources` of `fs-forms-run` for the modules of the starter (plan `PLAN-quelle-und-abgleich`
//! sections 2 to 4, order SQ-4). The window asks for the contract a description names (`groups@>=0.1.0, <0.2.0`); the host
//!
//! 1. looks the module up in the registry (bundled, or loaded only through the verifier `SystemPackaged`; border 1),
//! 2. compares the name and the contract version of the module with the range (border 2: `host-notice-data-contract`, never silent),
//! 3. reads `catalog/forms.json` of the module (what forms it offers, which field fills which channel),
//! 4. starts and connects the service from the module folder only (border 3), on the socket `default_socket(module)` (border 4),
//! 5. reads the pages, with the answers treated as foreign data (border 5), and
//! 6. runs a command only in the own name space of the module (border 6, [`StarterSources::invoke`]).
//!
//! A service that says `provider = "fake"` gives records the window shows as "Sample data" (border 7, done by `FormRecords`).
//!
//! Pattern: Adapter (the port `Sources` of fs-forms-run, the contract `FormSource` of fs-interfaces) + Facade over four small parts.

use super::{
    answer::Limits,
    declared,
    fetched::Fetched,
    invoke,
    known::{Known, Modules},
    opening::Wish,
    part::{Again, Part},
    probe::{self, Probed},
    range, service,
};

use super::admission::ModuleName;
use super::describe::describe;
use super::entries::{Entry, Wire, select};
use super::invoke::Written;
pub use super::lines::{line, read_lines};
use super::outdated_words;
use fs_forms_bind::ModuleForm;
use fs_forms_run::{Coded, FormRecords};
/// The sources of the starter.
#[derive(Clone, Debug)]
pub struct StarterSources {
    pub(super) modules: Modules,
    pub(super) limits: Limits,
    /// A one-time command (`--picture`, `--check-system`): a service this run started is ended when the run is done.
    pub(super) end_started: bool,
    pub(super) once: super::once::Once, // the parts opened so far, for the end of a one-time run (`once.rs`)
    /// What the composition root registered: the check of module services and who keeps what a one-time run started (`kept.rs`).
    pub(super) registered: crate::Registered,
    pub(super) link: fs_interfaces::object::LinkPlan, // `fs:link` of the program (`ways.rs`)
    pub(super) admission: std::sync::Arc<dyn super::admission::Admission>, // who may be connected (`admission.rs`)
    /// Which module owns which data type of the program (`declared_types.rs`); none = no `ref:` field can be resolved.
    pub(super) types: std::sync::Arc<super::declared_types::DeclaredTypes>,
    /// The name this host says in `introduce` (the program it opens); empty = `fs-starter`.
    pub(super) program: Option<String>,
    /// The number of this window of the program (`#k`, `slots.rs`); `None` = a window of the process counter only.
    pub(super) slot: Option<u8>,
    /// Where the calendar names are (`dates/<tag>/names.blob`) and whether the line "no package" was said (`dates.rs`).
    pub(super) dates: super::dates::Place,
    /// Who may reach the settings module (`settings.rs`): closed unless the host opens it.
    pub(super) settings: std::sync::Arc<dyn super::settings::SettingsGrant>,
    /// The line `app.settings` of the window (`settings_port.rs`); `None`: the line stays locked.
    pub(super) settings_port: Option<std::sync::Arc<crate::settings_port::InstalledSettings>>,
    /// How long and how often a module that waits for its owner is asked again (data, `patience.rs`).
    pub(super) patience: super::patience::Patience,
    /// The live tasks that ask again, one per module (`ready_refresh.rs`); shared by the clones of the sources.
    pub(super) waiters: super::ready_refresh::Waiters,
}

impl StarterSources {
    /// The modules of this binary and of the system folder, the standard borders.
    #[must_use]
    pub fn standard() -> Self {
        Self::new(Modules::standard(), Limits::default())
    }

    /// Given modules and borders (tests).
    #[must_use]
    pub fn new(modules: Modules, limits: Limits) -> Self {
        Self {
            dates: super::dates::Place::of(modules.places()),
            modules,
            limits,
            end_started: false,
            once: super::once::Once::default(),
            registered: crate::Registered::default(),
            link: fs_interfaces::object::LinkPlan::default(),
            admission: std::sync::Arc::new(super::admission::FirstSourceOnly),
            types: std::sync::Arc::default(),
            program: None,
            slot: None,
            settings: std::sync::Arc::new(super::settings::ClosedToDescriptions),
            settings_port: None,
            patience: super::patience::Patience::default(),
            waiters: super::ready_refresh::Waiters::default(),
        }
    }

    /// For a one-time command: the services this run started itself are ended again after the read (never one that was up before).
    #[must_use]
    pub fn ending_what_it_started(mut self) -> Self {
        self.end_started = true;
        self
    }

    /// The module and its declared forms for `range`, WITHOUT starting a service: what `--check` shows. The same road the window
    /// takes before it connects.
    ///
    /// # Errors
    /// `host-notice-source-unknown` (no such module), `host-notice-module-too-old`, `host-notice-data-contract` (outside the range, unreadable range or
    /// `forms.json` that cannot be read).
    pub fn declared(&self, range: &str) -> Result<(&Known, Vec<ModuleForm>), Coded> {
        let (known, entries) = self.declared_entries(range)?;
        Ok((known, entries.into_iter().map(|e| e.form).collect()))
    }

    /// [`Self::declared`] with the `type` of each entry: the registry the sources of a layout choose from ([`select`]).
    ///
    /// # Errors
    /// As [`Self::declared`].
    pub fn declared_entries(&self, range: &str) -> Result<(&Known, Vec<Entry>), Coded> {
        // the blank form `groups >=0.1 <0.2` (no `@`) names its module by the first word: the refusal says how a need is written
        // the ONE derivation of the name, the same the border admits by (`admission.rs`)
        let module = ModuleName::of_range(range);
        let name = module.as_str();
        let contract = |why: &str| {
            Coded::new("host-notice-data-contract")
                .with("contract", name)
                .with("cause", why)
        };
        let Some(known) = self.modules.find(name) else {
            return Err(self.modules.unbound(name));
        };
        match range::fits(range, &known.contract_version) {
            Ok(true) => {}
            Ok(false) => {
                let c = known.with_versions(contract("version"));
                // the module is the old one: name its package and say what to do (ADR 0104: "please update", never silent)
                return Err(if range::too_old(range, &known.contract_version) {
                    c.with("package", format!("fs-module-{name}"))
                        .with("action", "update")
                } else {
                    c
                });
            }
            Err(reason) => return Err(contract("range").with("reason", reason)),
        }
        let forms = declared::entries_in(known.catalog().as_ref()).map_err(contract)?;
        Ok((known, forms))
    }

    /// The program this host opens: the name `introduce` says for its windows (history and the line `by=`), never a right.
    #[must_use]
    pub fn named(mut self, program: &str) -> Self {
        self.program = Some(program.to_owned());
        self
    }

    /// The number of this window (`<program>#<k>` is its instance in `introduce`); without it the instance is process id and counter.
    #[must_use]
    pub fn slot(mut self, slot: Option<u8>) -> Self {
        self.slot = slot;
        self
    }

    /// The modules this host knows (what the registry took in, and what it refused).
    #[must_use]
    pub fn modules(&self) -> &Modules {
        &self.modules
    }

    /// Start the service of `module` (the one road of the window: `ensure_single`, version handshake, heartbeat), read the forms it
    /// declares WITHOUT a layout (no source says a type: a form declared for several types is read for the primary type only, the
    /// rest is said; [`select`]), and answer what was read as `read_lines`. A form that needs a record scope (`single-record`) is not
    /// read but named in `Probed::not_probed`. A window reads by the `(number, type, scope)` of its layout sources instead
    /// (`Sources::connect_wanted`). A one-time command builds the sources with [`Self::ending_what_it_started`], so a service this
    /// call started is ended again.
    ///
    /// # Errors
    /// `host-notice-source-unknown` (no such module), `host-notice-data-contract` (the forms cannot be read), else the
    /// `host-notice-data-*` codes of the connection.
    pub fn probe(&self, module: &str) -> Result<Probed, Coded> {
        let known = self
            .modules
            .find(module)
            .ok_or_else(|| Coded::new("host-notice-source-unknown").with("contract", module))?;
        let entries = declared::entries_in(known.catalog().as_ref()).map_err(|why| {
            Coded::new("host-notice-data-contract")
                .with("contract", module)
                .with("cause", why)
        })?;
        let began = std::time::Instant::now();
        let chosen = select(&entries, &[]);
        chosen.say(module);
        let (wires, not_probed) = probe::split(chosen);
        let (records, scoped) = self.read_probe(known, &wires)?;
        // a source 0 read only tolerates `not-ready` (`Wire::tolerates`): the service is up and holds nothing yet
        let empty = probe::empty_of(&records.problems);
        Ok(Probed {
            read: read_lines(module, &records, began.elapsed()),
            not_probed,
            empty,
            scoped_skipped: probe::keys(&scoped),
        })
    }

    /// A handle of `module` for a call without a window: opened by its first job, gone with the value.
    pub(super) fn part_later(&self, module: &str) -> Part {
        Part::later(Again {
            sources: self.clone(),
            part: module.to_owned(),
            wish: Wish::default(),
        })
    }

    /// Read every form of `known` over its handle, with the command set of the module on each form (what `allowed` asks), and the
    /// level the host works with for this service.
    pub(super) fn read_level(
        &self,
        part: &Part,
        known: &Known,
        wires: &[Wire],
    ) -> Result<Fetched, Coded> {
        let catalog = known.catalog();
        let mut read = self.fetch_when_ready(part, known, catalog.as_ref(), wires)?;
        self.decorate(known, &mut read.records)?;
        Ok(read)
    }

    /// [`service::fetch`], asked again while the module is still making itself ready (a cold first start: it listens, but `hello` is not
    /// answered yet). The wait is the object of `cold_wait.rs` over the data; any other refusal is passed on at once.
    fn fetch_when_ready(
        &self,
        part: &Part,
        known: &Known,
        catalog: &dyn super::catalog::ModuleCatalog,
        wires: &[Wire],
    ) -> Result<Fetched, Coded> {
        let mut cold = super::cold_wait::ColdStart::shipped();
        cold.answer = self.limits.answer;
        use super::cold_wait::Waiting;
        let wait = super::cold_wait::Growing::of(&cold, super::cold_wait::RealStopwatch::default());
        let mut last = None;
        let mut done = None;
        wait.until(
            &mut || match service::fetch(part, known, catalog, wires, &self.limits) {
                Err(code) if service::is_not_ready_yet(&code) => {
                    last = Some(code);
                    false
                }
                other => {
                    done = Some(other);
                    true
                }
            },
        );
        done.unwrap_or_else(|| Err(last.unwrap_or_else(|| Coded::new(service::UNREACHABLE))))
    }

    /// What every read of a module gets besides its rows: the command keys, the description of the data type of each form
    /// (`catalog/types.bin`) and the words of the module (`catalog/texts/`). A module without them is read as before.
    ///
    /// # Errors
    /// `host-notice-data-contract` (cause `types-<cause>`) for a `types.bin` that cannot be used.
    fn decorate(&self, known: &Known, records: &mut FormRecords) -> Result<(), Coded> {
        let keys = self.command_keys(&known.name);
        for data in &mut records.forms {
            data.commands.clone_from(&keys);
        }
        describe(
            known.catalog().as_ref(),
            &known.name,
            records,
            &self.date_data(),
        )?;
        outdated_words::tell(records, self.program.as_deref().unwrap_or(&known.name));
        Ok(())
    }

    /// The forms of `module` read again over its handle (after an accepted call): what the port `Writer` gives the window to show.
    ///
    /// # Errors
    /// `host-notice-source-unknown`, else the codes of the connection.
    pub(super) fn read_forms(
        &self,
        part: &Part,
        module: &str,
        wires: &[Wire],
    ) -> Result<FormRecords, Coded> {
        let known = self
            .modules
            .find(module)
            .ok_or_else(|| Coded::new("host-notice-source-unknown").with("contract", module))?;
        self.read_level(part, known, wires).map(|read| read.records)
    }

    /// The raw contract keys of the command set of `module` (what a form may bind a command channel to).
    #[must_use]
    pub fn command_keys(&self, module: &str) -> Vec<String> {
        self.modules
            .commands(module)
            .filter_map(|e| e.key.clone())
            .collect()
    }

    /// Run a command of a module on a record. Only a command of the OWN name space of the module that is in its set (`commands.json`)
    /// goes through (border 6); the shared `app.*` commands, another module's and a name the module never listed are refused.
    /// `args` are the arguments by the FIELD names of the module (`args_of` made them); `record` is empty for a command without one.
    ///
    /// # Errors
    /// `host-notice-invoke-foreign` for a command that is not the module's own; the kind of a refusal of the service as its code
    /// (`form-source-bad-arguments` ...); else the codes of the connection.
    pub fn invoke(
        &self,
        module: &str,
        command: &str,
        record: &str,
        args: &[(String, String)],
    ) -> Result<Written, Coded> {
        if self.modules.find(module).is_none() {
            return Err(Coded::new("host-notice-source-unknown").with("contract", module));
        }
        let key = self.own_key(module, command)?;
        let part = self.part_later(module);
        let sent = invoke::call(&part, module, &key, record, args, &self.limits);
        self.ended(module, sent)
    }
}

#[cfg(test)]
#[path = "starter_tests.rs"]
mod read_lines_tests;

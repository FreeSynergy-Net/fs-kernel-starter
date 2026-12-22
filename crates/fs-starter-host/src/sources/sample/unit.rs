//! One sample source: a `SampleModule` held in this process (`hold_in_process`, no socket, no second process) behind the wrapper
//! `Guarded`, with the `Session` of the window on it. Reading goes through `read_pages` on the capability of the module, exactly as
//! for a service.
//!
//! Pattern: Adapter (the hold of a local capability in place of the hold of a socket; same handle `Hold`, same `Session`).

use std::sync::Arc;

use capnp::capability::FromClientHook;
use fs_forms_bind::ModuleForm;
use fs_forms_run::{ChangeCounter, Coded, SourceId, Want};
use fs_forms_testdata::{SampleModule, SampleSet};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::module::Actor;
use fs_kernel_types::{BasicValue, PersonArt, PersonRef, Reference};
use fs_rpc::{Caller, FixedPerson, Guarded, Job, PerConnection, Ports, hold_in_process};

use super::make::{NAME, failed};
use crate::sources::answer::Limits;
use crate::sources::entries::{Entry, Wanted, Wire, select};
use crate::sources::follow::Wires;
use crate::sources::pages::{Pages, read_pages};
use crate::sources::part::Part;
use crate::sources::service::{UNREACHABLE, cause};
use crate::sources::session::Session;
use crate::sources::watch::Identity;

/// The person of the sample: made up, in this process only; it owns nothing and is no account.
const PERSON: &str = "urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01";

fn person() -> PersonRef {
    PersonRef {
        id: Reference::parse(PERSON).expect("an absolute reference"),
        art: PersonArt::Person,
        abzug: None,
    }
}

/// A sample source of the description (`source` counts from 1) and the reads that go with it.
pub(super) struct Unit {
    source: u32,
    session: Arc<Session>,
    /// The reads of the whole window (the SAME [`Wires`] as the real road: a choice changes the scope of a read here, the records read again);
    /// this unit reads only those of its own source.
    wires: Wires,
    /// The names of the forms this source serves (whether it reads them now or not).
    forms: Vec<String>,
    limits: Limits,
}

impl Unit {
    /// Hold the module of `set` and introduce this window to it (history of the window, `app.undo`). `own` are the reads of this source
    /// ([`wires_of`]), which the shared `wires` of the window hold too.
    ///
    /// # Errors
    /// `host-notice-sample-module` (the set gives no module), `host-notice-data-unreachable` (cause `hold`, `introduce`).
    pub(super) fn start(
        set: SampleSet,
        source: u32,
        own: &[Wire],
        wires: Wires,
        me: &Identity,
        limits: Limits,
    ) -> Result<Self, Coded> {
        let forms = own.iter().map(|w| w.form.form.name.clone()).collect();
        // the module is `!Send` (built on the thread of the hold): checked here first, so the build there cannot fail
        SampleModule::new(&set).map_err(|e| failed("module", &e))?;
        let hold = hold_in_process(NAME, move || {
            let ports = Ports::new(|_: &Caller| Actor::Person, FixedPerson(person()));
            let module = SampleModule::new(&set).expect("the set was checked");
            Guarded::new(module, ports).bootstrap(&Caller::new("in-process", None))
        })
        .map_err(|_| cause(UNREACHABLE, NAME, "hold"))?;
        let session = Arc::new(Session::new(
            Arc::new(Part::standing(NAME, hold)),
            NAME,
            me.clone(),
            limits.time,
            ChangeCounter::new(),
        ));
        introduce(&session, me)?;
        Ok(Self {
            source,
            session,
            wires,
            forms,
            limits,
        })
    }

    pub(super) fn session(&self) -> &Arc<Session> {
        &self.session
    }

    /// Whether a call on the form `name` of `source` can go here: this source serves the form, and the call names this source or none.
    pub(super) fn serves(&self, source: SourceId, name: &str) -> bool {
        (source == SourceId::UNSAID || source.number() == self.source)
            && self.forms.iter().any(|f| f == name)
    }

    /// The pages of every form of this source that reads now (a source that reads nothing, `Want::reads_nothing`, gives none), read through the module.
    ///
    /// # Errors
    /// The codes of `read_pages`, `host-notice-data-unreachable` (cause `hold`).
    pub(super) fn read(&self) -> Result<Pages, Coded> {
        let source = self.source;
        let wires: Vec<Wire> = (self.wires.snapshot().into_iter())
            .filter(|w| w.source == source)
            .collect();
        let limits = self.limits;
        let job: Job<Result<Pages, Coded>> = Box::new(move |client| {
            Box::pin(async move {
                let source: form_source::Client = FromClientHook::new(client.hook);
                Ok(read_pages(&source, NAME, &wires, &limits).await)
            })
        });
        self.session.run(job)?
    }
}

/// The reads of one source at the start: with a `Want` of this source (`Want::n`), its scope goes to the module as it stands and only the forms
/// the blocks draw (`Want::forms`) are read, placed by the same `select` as for a service; without one (no layout asked) every
/// declared form is read in scope `""`. What `select` could not place is said on stderr, never silent.
pub(super) fn wires_of(declared: &[ModuleForm], source: u32, wants: &[Want]) -> Vec<Wire> {
    let wanted: Vec<Wanted> = wants
        .iter()
        .filter(|w| w.n == source)
        .map(|w| Wanted {
            n: w.n,
            data_type: w.data_type.clone(),
            // the template stays as it is: the shared `Wires` hold it idle (`idle_at_start`) and a choice fills it (`Followed::rescope`),
            // exactly as on the real road
            scope: w.scope.clone(),
            forms: w.forms.clone(),
        })
        .collect();
    if wanted.is_empty() {
        return declared
            .iter()
            .map(|form| Wire {
                source,
                data_type: form.data_type.clone(),
                form: form.clone(),
                scope: String::new(),
                follows: false,
            })
            .collect();
    }
    let entries: Vec<Entry> = declared
        .iter()
        .map(|form| Entry {
            form: form.clone(),
            data_type: form.data_type.clone(),
        })
        .collect();
    let chosen = select(&entries, &wanted);
    chosen.say(NAME);
    chosen.wires
}

/// `introduce`: the window says who it is (a revert is allowed only for the program that made the change).
fn introduce(session: &Session, me: &Identity) -> Result<(), Coded> {
    let (program, instance) = (me.program.clone(), me.instance.clone());
    let job: Job<()> = Box::new(move |client| {
        Box::pin(async move {
            let source: form_source::Client = FromClientHook::new(client.hook);
            let mut request = source.introduce_request();
            {
                let mut p = request.get();
                p.set_program(program.as_str());
                p.set_instance(instance.as_str());
                p.set_device("");
            }
            request
                .send()
                .promise
                .await
                .map(|_| ())
                .map_err(std::io::Error::other)
        })
    });
    session.run(job)
}

impl std::fmt::Debug for Unit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Unit")
            .field("forms", &self.forms.len())
            .finish_non_exhaustive()
    }
}

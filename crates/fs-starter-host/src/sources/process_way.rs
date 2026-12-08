//! The way `process`: the part is a module service of its own. Make sure ONE runs (spawn from the module folder, `ensure_single`),
//! ask its heartbeat, hold the connection. The heartbeat and the single instance live here and nowhere else in the opening.
//!
//! Pattern: Strategy (`Way<Hold>`, registered under `process`). Deviation: `open` of the contract takes only the part and answers
//! a `Refusal`, so what the host's own words need besides (the code with its parameters, the guard of a service this call started)
//! is left in the shared [`Opening`].

use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::Mutex;

use fs_forms_run::Coded;
use fs_interfaces::module::Refusal;
use fs_interfaces::object::{Keyed, PROCESS, Reply, Way};
use fs_rpc::{Hold, hold, hold_calling};

use super::end::EndOnDrop;
use super::hold_spec::{observer_of, spec_of};
use super::service::{self, UNREACHABLE, cause, socket_of};
use super::starter::StarterSources;
use super::watch::Attach;

/// Where the lines of a hold go.
pub(super) type Say = Box<dyn Fn(String) + Send>;

/// What ONE part wants besides a held connection (the window's own module at level 2: introduce and watch; its lines).
#[derive(Default)]
pub(super) struct Wish {
    pub attach: Option<Attach>,
    pub say: Option<Say>,
}

/// What the ways of one start share with the host that opens: the wishes going in, the codes and end guards coming out.
#[derive(Default)]
pub(super) struct Opening {
    wishes: Mutex<BTreeMap<String, Wish>>,
    failed: Mutex<BTreeMap<String, Coded>>,
    ends: Mutex<BTreeMap<String, EndOnDrop>>,
}

fn locked<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Opening {
    pub(super) fn wish(&self, part: &str, wish: Wish) {
        locked(&self.wishes).insert(part.to_owned(), wish);
    }

    /// The code of the way that could not open `part`.
    pub(super) fn failed(&self, part: &str) -> Option<Coded> {
        locked(&self.failed).remove(part)
    }

    /// The guard of a service the opening of `part` started in a one-time run.
    pub(super) fn end(&self, part: &str) -> Option<EndOnDrop> {
        locked(&self.ends).remove(part)
    }
}

pub(super) struct ProcessWay {
    pub sources: StarterSources,
    pub opening: std::sync::Arc<Opening>,
}

impl ProcessWay {
    fn reach(&self, part: &str) -> Result<Hold, Coded> {
        let me = &self.sources;
        let known = me
            .modules
            .find(part)
            .ok_or_else(|| Coded::new("host-notice-source-unknown").with("contract", part))?;
        let socket = socket_of(&known.name)?;
        let ours = Cell::new(false);
        let up = service::run(&me.limits, known, async {
            service::up(known, &socket, &me.limits, &ours)
                .await
                .map(drop)?;
            service::beat(known, &socket).await.map(drop)
        });
        // a one-time run ends what it started itself, even when the hold below fails
        if me.end_started && ours.get() {
            locked(&self.opening.ends).insert(part.to_owned(), EndOnDrop::new(socket));
        }
        up?;
        let wish = locked(&self.opening.wishes)
            .remove(part)
            .unwrap_or_default();
        let say = wish.say.unwrap_or_else(|| Box::new(|l| eprintln!("{l}")));
        let spec = spec_of(known, &me.limits)?;
        let observer = observer_of(known, say);
        match wish.attach {
            None => hold(spec, observer),
            Some(attach) => hold_calling(spec, move || Box::new(attach), observer),
        }
        .map_err(|_| cause(UNREACHABLE, &known.name, "hold"))
    }
}

impl Keyed for ProcessWay {
    fn key(&self) -> &str {
        PROCESS
    }
}

impl Way<Hold> for ProcessWay {
    fn open<'a>(&'a self, part: &'a str) -> Reply<'a, Box<Hold>> {
        Box::pin(async move {
            self.reach(part).map(Box::new).map_err(|code| {
                let no = Refusal::of(&code.code, 502, part);
                locked(&self.opening.failed).insert(part.to_owned(), code);
                no
            })
        })
    }
}

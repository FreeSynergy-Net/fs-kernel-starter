//! The way `process`: the part is a module service of its own. Make sure ONE runs (spawn from the module folder, `ensure_single`),
//! ask its heartbeat, hold the connection. The heartbeat and the single instance live here and nowhere else in the opening.
//!
//! Pattern: Strategy (`Way<Arc<Hold>>`, registered under `process`, cargo feature `process`). Deviation: `open` of the contract takes only the part and answers
//! a `Refusal`, so what the host's own words need besides (the code with its parameters, the guard of a service this call started)
//! is left in the shared [`Opening`], as is the [`Upkeep`] of this way (renew, heartbeat). Every connection of this way, also one made
//! again by the hold, first asks whether the listening program may be used at all ([`Greeting`]).

use std::any::Any;
use std::cell::Cell;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use capnp::capability::Client;
use fs_forms_run::Coded;
use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::object::{Keyed, PROCESS, Reply, Way};
use fs_rpc::{Hold, OnAttach, hold_calling};
use futures::future::LocalBoxFuture;

use super::answer::Limits;
use super::end::EndOnDrop;
use super::hold_spec::{observer_of, spec_of};
use super::known::Known;
use super::level::with_history;
use super::opening::{Opening, locked};
use super::part::Upkeep;
use super::service::{self, UNREACHABLE, cause, socket_of};
use super::starter::StarterSources;
use super::watch::Attach;
use crate::registered::ServiceCheck;

/// The upkeep of a module service: the program file behind the socket and its heartbeat.
#[derive(Clone)]
struct Service {
    known: Known,
    socket: PathBuf,
    limits: Limits,
    check: Arc<dyn ServiceCheck>,
}

impl Upkeep for Service {
    fn renew(&self) -> Result<(), Coded> {
        let exe = service::exe_of(&self.known)?;
        let half = self.limits.time / 2;
        service::run(
            &self.limits,
            &self.known,
            self.check.renew(&self.known, &exe, &self.socket, half),
        )
    }

    fn beat(&self) -> Result<(), Coded> {
        service::run(&self.limits, &self.known, async {
            service::beat(&self.known, &self.socket).await.map(drop)
        })
    }
}

/// What happens first on every connection of this way: the listening program is looked at (a foreign one is never used, the
/// connection does not count), then, from the level that has history on, the window introduces itself and watches.
struct Greeting {
    service: Service,
    watch: Option<Attach>,
}

impl OnAttach for Greeting {
    fn attach(&self, client: Client) -> LocalBoxFuture<'_, io::Result<Box<dyn Any>>> {
        Box::pin(async move {
            let exe = service::exe_of(&self.service.known).map_err(refused)?;
            self.service
                .check
                .admit(&self.service.known, &exe, &self.service.socket)
                .await
                .map_err(refused)?;
            if let Some(watch) = &self.watch
                && with_history(client.clone()).await
            {
                return watch.attach(client).await;
            }
            Ok(Box::new(()) as Box<dyn Any>)
        })
    }
}

fn refused(code: Coded) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, code.code)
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
        let check = &me.registered.services;
        let up = service::run_within(me.limits.up_ceiling(), known, async {
            service::up(known, &socket, &me.limits, &ours, check.as_ref())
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
        let say = wish
            .say
            .unwrap_or_else(|| Arc::new(|l: String| eprintln!("{l}")));
        let spec = spec_of(known, &me.limits)?;
        let observer = observer_of(known, move |l| say(l));
        let upkeep = Service {
            known: known.clone(),
            socket: spec.socket.clone(),
            limits: me.limits,
            check: Arc::clone(check),
        };
        let greeting = Greeting {
            service: upkeep.clone(),
            watch: wish.attach,
        };
        let held = hold_calling(spec, move || Box::new(greeting), observer)
            .map_err(|_| cause(UNREACHABLE, &known.name, "hold"))?;
        locked(&self.opening.upkeeps).insert(part.to_owned(), Arc::new(upkeep));
        Ok(held)
    }
}

impl Keyed for ProcessWay {
    fn key(&self) -> &str {
        PROCESS
    }
}

impl Way<Arc<Hold>> for ProcessWay {
    fn open<'a>(&'a self, part: &'a str) -> Reply<'a, Box<Arc<Hold>>> {
        Box::pin(async move {
            self.reach(part)
                .map(|h| Box::new(Arc::new(h)))
                .map_err(|code| {
                    let no = Refusal::from_wire(&code.code, 502, part, None);
                    locked(&self.opening.failed).insert(part.to_owned(), code);
                    no
                })
        })
    }
}

//! What a window brings up BEFORE the service of its module: the modules the module `requires` (`catalog/commands.json`, see [`super::order`]),
//! the whole chain, each after the modules it needs. The ORDER is the one of `--check-system` (`order::plan`, the one sort); here only the
//! modules the chain of the window needs are taken from it, the others are not touched.
//!
//! What it does with them: a module that is up already is never ended (only held while the window lives); one this call starts stays up as long as the
//! window lives (the hold, like the one of the module itself) and, for a one-time run (`ending_what_it_started`), is ended after the module, in the reverse of
//! the order they were started in (the same `EndOnDrop` guards as `kept.rs`). For a window nothing is ended by the host: after the hold
//! dropped, the service ends by itself after its idle time, as the service of the module itself does (`--picture` ends the process before its records are dropped, so it leaves the module and the needs up alike).
//! A need that is `required: false` is not started (the module works without it; forcing it would start a program nobody asked for). A need
//! that cannot be met (not installed, too old, cycle, unreadable `requires`, service that does not start) is a notice of the window and a line
//! on stderr (`module-requires-*`, `host-notice-data-unreachable`), never silent; the module itself is still tried.
//!
//! Pattern: Topological order (`order::plan`) + RAII / Guard collection (the holds and end guards of the services this window brought up).

use std::collections::{BTreeMap, BTreeSet};

use fs_forms_run::Coded;
use fs_rpc::Hold;

use super::end::EndOnDrop;
use super::hold_spec::hold_plain;
use super::known::{Known, Modules};
use super::order::{self, Finding};
use super::service::{self, UNREACHABLE, cause, socket_of};
use super::starter::{StarterSources, line};

impl Modules {
    /// The modules `name` needs (its required needs, and theirs, and so on), each after the modules it needs, and the findings about
    /// them or about `name` ([`order::plan`] over all modules; the chain is cut out of its answer).
    #[must_use]
    pub fn needed_by(&self, name: &str) -> (Vec<&Known>, Vec<Finding>) {
        let planned = self.planned();
        let needs: BTreeMap<&str, &order::Planned> =
            planned.iter().map(|p| (p.name.as_str(), p)).collect();
        let mut chain: BTreeSet<&str> = BTreeSet::new();
        let mut open = vec![name];
        while let Some(module) = open.pop() {
            let Some(Ok(wanted)) = needs.get(module).map(|p| &p.needs) else {
                continue;
            };
            for need in wanted.iter().filter(|n| n.required) {
                if needs.contains_key(need.module.as_str()) && chain.insert(&need.module) {
                    open.push(&need.module);
                }
            }
        }
        // a cycle may lead back to the module itself: it is the window's own, not a need
        chain.remove(name);
        let plan = order::plan(&planned);
        let known = plan
            .sequence
            .iter()
            .filter(|n| chain.contains(n.as_str()))
            .filter_map(|n| self.find(n))
            .collect();
        let findings = plan
            .findings
            .into_iter()
            .filter(|f| f.involves(|m| m == name || chain.contains(m)))
            .collect();
        (known, findings)
    }
}

/// One service this window brought up: its hold (dropped first) and, for a one-time run that started it, the guard that ends it.
struct Brought {
    _hold: Hold,
    _end: Option<EndOnDrop>,
}

/// The services a window brought up for its module; dropped after the module's own hold: the last one started goes first.
#[derive(Default)]
pub(super) struct Needs(#[allow(dead_code)] Vec<Brought>); // RAII: only dropping it matters

impl StarterSources {
    /// Bring up the modules `module` needs, in order. Returns what stays up while the records live and the notices (code, never silent)
    /// of every need that could not be met.
    pub(super) fn bring_up_needs(&self, module: &str) -> (Needs, Vec<Coded>) {
        let (chain, findings) = self.modules.needed_by(module);
        let mut notices: Vec<Coded> = Vec::new();
        for finding in &findings {
            eprintln!("fs-starter: {}", finding.line());
            notices.push(finding.coded());
        }
        let mut held = Vec::new();
        for known in chain {
            match self.bring_up(known) {
                Ok(one) => held.push(one),
                Err(code) => {
                    eprintln!("fs-starter: {}", line(&code));
                    notices.push(code);
                }
            }
        }
        // the last started is the first to go (a Vec drops its first element first)
        held.reverse();
        (Needs(held), notices)
    }

    /// Start the service of one needed module (the one road of the window: `ensure_single`) and hold it. A service that was up is only held.
    fn bring_up(&self, known: &Known) -> Result<Brought, Coded> {
        let socket = socket_of(&known.name)?;
        let ours = std::cell::Cell::new(false);
        let up = service::run(&self.limits, known, async {
            service::up(known, &socket, &self.limits, &ours)
                .await
                .map(drop)
        });
        // a one-time run ends what it started itself, even when the hold below fails
        let end = (self.end_started && ours.get()).then(|| EndOnDrop::new(socket));
        up?;
        let name = known.name.clone();
        let hold = hold_plain(known, &self.limits, move |l| eprintln!("{l}"))
            .map_err(|_| cause(UNREACHABLE, &name, "hold"))?;
        Ok(Brought {
            _hold: hold,
            _end: end,
        })
    }
}

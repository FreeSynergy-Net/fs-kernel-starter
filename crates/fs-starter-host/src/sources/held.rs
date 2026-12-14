//! The records of a window that HOLDS its module: while the window lives, one connection to the service stands (`fs_rpc::hold`), so the
//! module does not end after its idle time; the window closing drops the records, the connection is closed, and the module ends by
//! itself after the idle time. Every attach, re-attach, give-up and the end is said on stderr (`fs-starter: hold module=M attached`,
//! `... attached resync`, `... gave-up`, `... detached`), never silent. A command still goes over its own connection per call.
//!
//! Pattern: Decorator (the records of the read, plus the handle; the gesture side of the port `Records` is passed on to the wrapped
//! `FormRecords` by the macro `delegate_gestures!`, the read side by hand, except `history`, `step_back` and `changed` (the session answers them) and
//! `reread` (read through the writer); a method left out would silently fall back to the locked default of the trait; the test
//! `no_method_of_the_port_falls_back_to_its_default` is red for it, a method ADDED to the trait has to be put into that test too) + RAII (the table [`Links`]: the handle is the registration) + Observer (`HoldEvent`).

use std::sync::Arc;

use super::entries::Wire;
use super::follow::{Followed, Wires, reload};
use super::links::{Held, Links};
use super::range::Version;
use super::session::Session;
use super::watch::{Attach, Identity};
use fs_components_kanban::{Answer, Reason};
use fs_forms_run::{
    ChangeCounter, Coded, FormData, FormRecords, Records, SideItem, UndoState, Want,
};

/// What `connect` gives the window: the records of the read and, as long as they live, the table of the parts it holds.
///
/// A one-time command (`--picture`) holds too (with history at level 2); the service it started itself ends when these records are
/// dropped, one that was up before stays.
pub struct HeldRecords {
    records: Followed,
    /// The module of the window: the line of the table the history and the writes go to.
    module: String,
    links: Links,
    /// The changes of this window: the counter the watch of its connection and the task that waits for a module count on.
    counter: ChangeCounter,
}

impl HeldRecords {
    /// The records of a read of `module`, held by the handles of `links`.
    #[must_use]
    pub(super) fn new(records: FormRecords, module: &str, links: Links) -> Self {
        Self {
            records: Followed::new(records),
            module: module.to_owned(),
            links,
            counter: ChangeCounter::new(),
        }
    }

    /// The window counts its changes on `counter` (the one its connection watches and a waiting module is counted on).
    #[must_use]
    pub(super) fn counting(mut self, counter: ChangeCounter) -> Self {
        self.counter = counter;
        self
    }

    /// The parts this window holds, in the order they were opened (each after the parts it needs, its module last).
    #[must_use]
    pub fn parts(&self) -> Vec<&str> {
        self.links.parts().collect()
    }

    fn session(&self) -> Option<&Arc<Session>> {
        match self.links.get(&self.module) {
            Some(Held::Session(s)) => Some(s),
            _ => None,
        }
    }

    /// The connection that takes a write to the module (the port `Writer`); `None` = nothing can be written.
    #[must_use]
    pub fn writer(&self) -> Option<Arc<dyn fs_forms_run::Writer>> {
        self.records.writer.clone()
    }

    /// Read the forms of the module again through the writer ([`reload`]); a failed read leaves the notice `stale`, never silent.
    fn reload(&self) {
        reload(&self.records);
    }

    /// The sources that follow a choice of the page (`Want::follows`) and the reads they are made of: after a choice
    /// the records read those again ([`Records::rescope`]).
    #[must_use]
    pub(super) fn following(mut self, wants: Vec<Want>, wires: Wires) -> Self {
        self.records = self.records.following(wants, wires);
        self
    }

    /// A command of the host itself (`app.undo`, `app.redo`): one step back or forward. `None` = not a command of this kind.
    #[must_use]
    pub fn answer_app(&self, command: &str) -> Option<Answer> {
        match command {
            crate::registry::UNDO => Some(self.step_back(false)),
            crate::registry::REDO => Some(self.step_back(true)),
            _ => None,
        }
    }
}

// The gesture side (command_of .. naming_field) is the macro `delegate_gestures!` (one list in fs-forms-run); the read side stays by hand
// because it is not part of the macro; `contract_tests` guards both.
impl Records for HeldRecords {
    fn side(&self) -> Vec<SideItem> {
        self.records.side()
    }
    fn is_sample(&self) -> bool {
        self.records.is_sample()
    }
    fn module_words(&self) -> Option<Arc<dyn fs_forms_run::ModuleWords>> {
        self.records.module_words()
    }
    fn clock(&self) -> Arc<dyn fs_forms_run::Clock> {
        self.records.clock()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        self.records.forms()
    }
    fs_forms_run::delegate_gestures!(me => me.records);
    fn reread(&self) -> Result<(), Coded> {
        // `FormRecords::reread` is the default (nothing is read); the module is read through the writer, as after a step back
        self.reload();
        Ok(())
    }
    fn unavailable(&self) -> Option<String> {
        self.records.unavailable()
    }
    fn stale(&self) -> Option<String> {
        self.records.stale()
    }
    fn source_problems(&self) -> Vec<(u32, Coded)> {
        self.records.source_problems()
    }
    fn history(&self) -> UndoState {
        self.session()
            .map_or_else(UndoState::default, |s| s.state())
    }
    fn step_back(&self, redo: bool) -> Answer {
        let Some(session) = self.session() else {
            return Answer::Refused(Reason::new("unsupported", ""));
        };
        if let Err(c) = session.step_back(redo) {
            // visible, never silent; the unit stays in the history
            eprintln!("fs-starter: {}", super::starter::line(&c));
            return Answer::Refused(Reason::new(c.code, ""));
        }
        // accepted: the forms are read again, as after a write
        self.reload();
        Answer::Accepted
    }
    fn changed(&self) -> u64 {
        // one counter: the session of a level 2 window holds the same one; a window of a waiting module (level 1) has no session
        self.session()
            .map_or_else(|| self.counter.get(), |s| s.counter())
    }
}

/// What a window at level 2 introduces and watches on the connection of its module: who it is, its forms (each with the scope of its
/// source) and the counter of the changes.
pub(super) fn attach_of(
    module: &str,
    me: Identity,
    forms: &[Wire],
    counter: &ChangeCounter,
) -> Attach {
    Attach {
        module: module.to_owned(),
        me,
        forms: forms
            .iter()
            .map(|w| {
                // ONE spelling on the wire: `name@x.y.z` (a form never raises its patch); the scope is the one of its source
                let key = fs_interfaces::forms::key(
                    &w.form.form.name,
                    &Version::new(
                        u64::from(w.form.form.major),
                        u64::from(w.form.form.minor),
                        0,
                    ),
                );
                (key, w.scope.clone())
            })
            .collect(),
        counter: counter.clone(),
    }
}
#[cfg(test)]
mod contract_tests;
#[cfg(test)]
mod forwarding_tests;
#[cfg(test)]
mod run_tests;
#[cfg(test)]
mod tests;

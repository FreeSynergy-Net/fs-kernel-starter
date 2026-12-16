//! The choice of a select without its drawing: the options, the choice and its tie to the page scope.
//!
//! Pattern: Observer + Facade — a clonable handle over the pure `State`; the choice goes to the `PageScope` (under the name of the
//! scope of the source) and a choice made there comes back through the listener of the scope. Whoever draws it (the dropdown of
//! `view.rs`, the names of a frame in `record_names.rs`) shares this one handle; `Live` is its word "draw again" and does nothing
//! while nobody has built a drawing of it.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use fs_components_core::page_scope::{NoScope, PageScope, Subscription};

use super::model::{Entry, Props, State, Wait};
use crate::live::Live;

type OnChange = Arc<dyn Fn(&[String]) + Send + Sync>;

/// Clones share the state, the scope and the callback.
#[derive(Clone)]
pub(super) struct Choice {
    scope_name: String,
    state: Arc<Mutex<State>>,
    scope: Arc<dyn PageScope>,
    live: Live,
    on_change: Option<OnChange>,
    /// Signs off from the scope when the last clone is gone (the listener holds only a weak reference).
    #[allow(dead_code, reason = "held for its Drop: it signs the listener off")]
    hearing: Option<Arc<Subscription>>,
}

impl Choice {
    pub(super) fn new(scope_name: &str, entries: Vec<Entry>, props: Props) -> Self {
        Self {
            scope_name: scope_name.to_owned(),
            state: Arc::new(Mutex::new(State::new(entries, props))),
            scope: Arc::new(NoScope),
            live: Live::new(),
            on_change: None,
            hearing: None,
        }
    }

    pub(super) fn scope_name(&self) -> &str {
        &self.scope_name
    }

    pub(super) fn live(&self) -> Live {
        self.live
    }

    /// See `Select::scope`.
    pub(super) fn attach(&mut self, scope: Arc<dyn PageScope>) {
        let (name, state, live) = (
            self.scope_name.clone(),
            Arc::downgrade(&self.state),
            self.live,
        );
        self.hearing = Some(Arc::new(scope.listen(Arc::new(move |changed, iri| {
            if changed == name
                && let Some(state) = state.upgrade()
            {
                follow(&state, live, iri);
            }
        }))));
        self.scope = scope;
        let held = self.scope.chosen(&self.scope_name);
        let (mine, settled) = {
            let mut s = self.slot();
            if let Some(iri) = held.as_deref()
                && !s.props().multiple
                && !s.choose(iri)
            {
                s.lost(iri); // a scope on a record that is no option (any more): the way after removal
            }
            s.begin(held.as_deref());
            (
                s.chosen_one(),
                !s.props().multiple && *s.wait() == Wait::Ready,
            )
        };
        if settled && mine != self.scope.chosen(&self.scope_name) {
            self.report();
        }
    }

    pub(super) fn set_on_change(&mut self, handler: OnChange) {
        self.on_change = Some(handler);
    }

    pub(super) fn slot(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn set_entries(&self, entries: Vec<Entry>) {
        let held = self.scope.chosen(&self.scope_name);
        {
            let mut s = self.slot();
            s.set_wait(Wait::Ready);
            s.set_entries(entries);
            s.begin(held.as_deref());
        }
        self.report();
        self.live.refresh_now();
    }

    pub(super) fn choose(&self, iri: &str) -> bool {
        let done = self.slot().choose(iri);
        if done {
            self.changed();
        }
        done
    }

    /// Take the choice back; with a single option it stays chosen.
    pub(super) fn clear(&self) {
        let done = self.slot().clear();
        if done {
            self.changed();
        }
    }

    pub(super) fn toggle(&self, iri: &str) {
        let done = self.slot().toggle(iri);
        if done {
            self.changed();
        }
    }

    /// Text typed into the field of `suggest`; the field is not drawn again while the person types.
    pub(super) fn type_text(&self, now: &str) {
        let hit = self.slot().type_text(now);
        if hit.is_some() {
            self.report();
            self.tell();
        }
    }

    pub(super) fn set_wait(&self, wait: Wait) {
        self.slot().set_wait(wait);
        self.live.refresh_now();
    }

    fn report(&self) {
        let s = self.slot();
        if !s.props().multiple {
            let one = s.chosen_one();
            drop(s);
            self.scope.choose(&self.scope_name, one.as_deref());
        }
    }

    fn changed(&self) {
        self.report();
        self.live.refresh_now();
        self.tell();
    }

    fn tell(&self) {
        if let Some(handler) = &self.on_change {
            let chosen = self.slot().chosen();
            handler(&chosen);
        }
    }
}

/// The scope changed from outside: take the choice over (not with `multiple`), draw again when it changed.
fn follow(state: &Mutex<State>, live: Live, iri: Option<&str>) {
    let done = {
        let mut s = state.lock().unwrap_or_else(PoisonError::into_inner);
        if s.props().multiple {
            false
        } else {
            match iri {
                Some(iri) => s.choose(iri),
                None => s.clear(),
            }
        }
    };
    if done {
        live.refresh_now();
    }
}

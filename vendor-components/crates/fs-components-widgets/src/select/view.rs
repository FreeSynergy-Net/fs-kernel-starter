//! The select as an element and its handle.
//!
//! Pattern: Facade — the dropdown over the choice (`choice.rs`: state, page scope, listeners); this file only draws it.

use std::sync::{Arc, MutexGuard};

use blinc_layout::div::div;
use fs_components_core::page_scope::PageScope;

use super::after_removal::AfterRemoval;
use super::choice::Choice;
use super::inner::{Act, Inner, Plain};
use super::labels::Labels;
use super::model::{Entry, Props, State, Wait};
use crate::Element;
use crate::tooltip::Tooltip;

type OnCreate = Arc<dyn Fn(&Select) + Send + Sync>;

/// A select. Clones share the state, the scope and the callbacks.
#[derive(Clone)]
pub struct Select {
    id: String,
    labels: Labels,
    choice: Choice,
    inner: Arc<dyn Inner>,
    /// The pixels the place gives; `None`: the place did not say.
    room: Option<f32>,
    on_create: Option<OnCreate>,
}

impl Select {
    /// A select over `entries` (the records of the source whose scope is `scope_name`: `boards`, `calendars`). Ids: `<id>-trigger`,
    /// `<id>-option-<iri>`, `<id>-create`, `<id>-field`.
    pub fn new(scope_name: &str, labels: &Labels, entries: Vec<Entry>, props: Props) -> Self {
        Self {
            id: "select".to_owned(),
            labels: labels.clone(),
            choice: Choice::new(scope_name, entries, props),
            inner: Arc::new(Plain::new()),
            room: None,
            on_create: None,
        }
    }

    /// A select over a choice that is already made (and tied to its scope).
    pub(super) fn over(choice: Choice, labels: &Labels) -> Self {
        Self {
            id: "select".to_owned(),
            labels: labels.clone(),
            choice,
            inner: Arc::new(Plain::new()),
            room: None,
            on_create: None,
        }
    }

    /// The prefix of the ids.
    #[must_use]
    pub fn id(mut self, id: &str) -> Self {
        id.clone_into(&mut self.id);
        self
    }

    /// The scope of the page: a choice is written to it; a choice already there is taken (when it is one of the options); an
    /// option that is chosen only because it is the only one is written to it. A choice there that is no option (any more)
    /// is taken back (the scope is told `None`, or the option the way after removal chose). Then the start ([`Self::at_start`]).
    /// Set [`Self::after_removal`] and [`Self::at_start`] first. The scope's listener keeps this select in step.
    #[must_use]
    pub fn scope(mut self, scope: Arc<dyn PageScope>) -> Self {
        self.choice.attach(scope);
        self
    }

    /// What is chosen when the chosen option is gone (attribute `after-removal`: `first` by default, or `none`); set it before
    /// [`Self::scope`].
    #[must_use]
    pub fn after_removal(self, way: Arc<dyn AfterRemoval>) -> Self {
        self.slot().set_after_removal(way);
        self
    }

    /// What to do when the person presses the offer "New ..." (the trigger `create`: it opens the command dialog). Without it
    /// there is no offer, and an empty select says why.
    #[must_use]
    pub fn on_create(self, handler: impl Fn() + Send + Sync + 'static) -> Self {
        self.on_create_with(move |_| handler())
    }

    /// Like [`Self::on_create`], and the handler gets the select (to choose the record it made, or to set the new options).
    #[must_use]
    pub fn on_create_with(mut self, handler: impl Fn(&Select) + Send + Sync + 'static) -> Self {
        self.on_create = Some(Arc::new(handler));
        self
    }

    /// Call `handler` with the chosen IRIs after every change by the person.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&[String]) + Send + Sync + 'static) -> Self {
        self.choice.set_on_change(Arc::new(handler));
        self
    }

    /// Swap the inner part (another control for the same state).
    #[must_use]
    pub fn inner(mut self, inner: Arc<dyn Inner>) -> Self {
        self.inner = inner;
        self
    }

    /// The place gives `room` pixels: the control is as wide as that, and no wider than the style says (`--select-width`,
    /// 260 px by default; also the width without this).
    #[must_use]
    pub fn fit(mut self, room: f32) -> Self {
        self.room = Some(room.max(0.0));
        self
    }

    pub(super) fn slot(&self) -> MutexGuard<'_, State> {
        self.choice.slot()
    }

    /// The chosen IRIs now.
    pub fn chosen(&self) -> Vec<String> {
        self.slot().chosen()
    }

    /// True when `filter` was asked for and the inner part cannot do it (the state `unsupported`).
    pub fn unsupported(&self) -> bool {
        self.slot().unsupported()
    }

    /// New options after the source changed (for instance a record was created: it is chosen with [`Self::choose`]).
    pub fn set_entries(&self, entries: Vec<Entry>) {
        self.choice.set_entries(entries);
    }

    /// Choose a record from the program (also the one just created); false when it is no option.
    pub fn choose(&self, iri: &str) -> bool {
        self.choice.choose(iri)
    }

    /// How far the reading of the source is (`input.load`). While it is on its way or failed, the options and the choice stay as
    /// they are and the scope is not told; with no option yet nothing is offered to create. Ready again: [`Self::set_entries`].
    pub fn set_wait(&self, wait: Wait) {
        self.choice.set_wait(wait);
    }

    /// Like [`Self::set_wait`], for a select that is built waiting.
    #[must_use]
    pub fn waiting(self, wait: Wait) -> Self {
        self.slot().set_wait(wait);
        self
    }

    fn act(&self) -> Act {
        let (pick, tick, typed) = (
            self.choice.clone(),
            self.choice.clone(),
            self.choice.clone(),
        );
        Act {
            pick: Arc::new(move |iri| {
                pick.choose(iri);
            }),
            tick: Arc::new(move |iri| tick.toggle(iri)),
            typed: Arc::new(move |now| typed.type_text(now)),
            create: self.on_create.clone().map(|handler| {
                let me = self.clone();
                Arc::new(move || handler(&me)) as Arc<dyn Fn() + Send + Sync>
            }),
        }
    }

    fn control(&self) -> blinc_layout::div::Div {
        let (state, act) = (self.slot().clone(), self.act());
        let mut root = div().id(&self.id).class("fs-select").attr(
            "data-select-mode",
            format!("{:?}", state.mode()).to_lowercase(),
        );
        if self.room.is_none() {
            root = root.class("fs-select-unfitted");
        }
        if state.entries().is_empty() {
            root = root.class("fs-select-empty");
        }
        let drawn = self
            .inner
            .draw(self.room, &self.id, &state, &self.labels, &act);
        if state.unsupported() {
            // ADR 0096 H-K5: no extra line; the reason is in the tooltip of the control, which stays usable
            let tip = Tooltip::new(&self.labels.filter_unsupported)
                .id(&format!("{}-unsupported", self.id));
            root = root
                .class("fs-select-unsupported")
                .attr("data-state", "unsupported")
                .child(tip.attach(drawn));
        } else {
            root = root.child(drawn);
        }
        root
    }

    /// The control, to place in a layout.
    pub fn build(&self) -> impl Element + use<> {
        let me = self.clone();
        self.choice.live().region("select", move || me.control())
    }
}

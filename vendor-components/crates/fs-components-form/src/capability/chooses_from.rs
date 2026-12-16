//! Choosing from a set of candidates.
//!
//! Pattern: Mixin over a State object, with a Strategy for the candidates (a fixed list or a search).

use std::sync::{Arc, Mutex};

use fs_types::value_kind::Written;
use fs_types::{Page, PageCursor};

use super::{Listing, Picked, Told, done, lock};
use crate::component::{ItemKey, Mounted, ViewState};

/// Pattern: Value Object – how many may be chosen. A closed set of two, from the field's `multiple`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// At most one.
    One,
    /// Any number.
    Many,
}

/// Pattern: Strategy – where candidates come from; replaces the three ports of today (`ChoiceSource`, `CandidateSource`,
/// `ReferenceSource`) at CV-15.
pub trait Candidates: Send + Sync {
    /// The candidates that fit what was typed, from `from` on.
    fn find(&self, typed: &Written, from: Option<&PageCursor>) -> Page<ItemKey>;
}

/// What [`Picks`] keeps.
struct Chosen {
    picked: Picked,
    typed: Written,
}

/// Pattern: State – what is chosen and what was typed; after-removal and at-start rules live here, once.
pub struct Picks {
    pick: Pick,
    candidates: Arc<dyn Candidates>,
    chosen: Mutex<Chosen>,
}

impl Picks {
    /// Nothing chosen, nothing typed.
    pub fn new(pick: Pick, candidates: Arc<dyn Candidates>) -> Self {
        Self {
            pick,
            candidates,
            chosen: Mutex::new(Chosen {
                picked: Picked::default(),
                typed: Written::new(""),
            }),
        }
    }

    /// Take the choice of `listing`: `Some` replaces the chosen, none keeps it; the typed text is kept.
    pub fn renew(&self, listing: &Listing) -> Told {
        let Some(picked) = listing.chosen() else {
            return done(false);
        };
        let mut chosen = lock(&self.chosen);
        let changed = &chosen.picked != picked;
        chosen.picked = picked.clone();
        done(changed)
    }

    /// One or many.
    pub fn pick(&self) -> Pick {
        self.pick
    }

    /// The candidates narrowed by what was typed, from `from` on.
    pub fn candidates(&self, from: Option<&PageCursor>) -> Page<ItemKey> {
        let typed = lock(&self.chosen).typed.clone();
        self.candidates.find(&typed, from)
    }

    /// Choose `item`.
    pub fn choose(&self, item: &ItemKey) -> Told {
        let mut chosen = lock(&self.chosen);
        if chosen.picked.0.contains(item) {
            return done(false);
        }
        if self.pick == Pick::One {
            chosen.picked.0.clear();
        }
        chosen.picked.0.push(item.clone());
        done(true)
    }

    /// Take `item` back.
    pub fn unchoose(&self, item: &ItemKey) -> Told {
        let mut chosen = lock(&self.chosen);
        let before = chosen.picked.0.len();
        chosen.picked.0.retain(|held| held != item);
        done(chosen.picked.0.len() != before)
    }

    /// What is chosen.
    pub fn chosen(&self) -> Picked {
        lock(&self.chosen).picked.clone()
    }

    /// Narrow the candidates by typing.
    pub fn narrow(&self, typed: &Written) -> Told {
        let mut chosen = lock(&self.chosen);
        let changed = &chosen.typed != typed;
        chosen.typed = typed.clone();
        done(changed)
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        let chosen = lock(&self.chosen);
        let mut view = ViewState::EMPTY;
        for item in &chosen.picked.0 {
            view.push_item("chosen", item);
        }
        if !chosen.typed.as_str().is_empty() {
            view.push("typed", chosen.typed.as_str());
        }
        view
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, view: &ViewState) -> Told {
        let picked = Picked(view.items("chosen"));
        let typed = view
            .entries()
            .into_iter()
            .find(|(key, _)| key == "typed")
            .map_or_else(String::new, |(_, text)| text);
        let typed = Written::new(&typed);
        let mut chosen = lock(&self.chosen);
        let changed = chosen.picked != picked || chosen.typed != typed;
        chosen.picked = picked;
        chosen.typed = typed;
        done(changed)
    }
}

/// Pattern: Mixin over a State object – choose from a set; one or many is a variant of the state, not another component.
pub trait ChoosesFrom: Mounted {
    /// The ONE accessor a component writes.
    fn picks(&self) -> &Picks;

    /// Choose `item`.
    fn choose(&self, item: &ItemKey) -> Told {
        self.picks().choose(item)
    }

    /// Take `item` back.
    fn unchoose(&self, item: &ItemKey) -> Told {
        self.picks().unchoose(item)
    }

    /// What is chosen.
    fn chosen(&self) -> Picked {
        self.picks().chosen()
    }
}

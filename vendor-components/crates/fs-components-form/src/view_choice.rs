//! Which view of a window is shown: [`ViewName`], the one holder [`ViewChoice`] and its refusal [`ViewRefused`].
//!
//! Pattern: State holder + Observer – the one active view of a window; menu, toolbar and components are told, never own it.

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use fs_types::{CheckedName, KindKey, TypeProblem};

use crate::page_scope::Subscription;

/// Pattern: Value Object – the word of a view (`month`, `week`, `details`), with the one word rule of [`KindKey`].
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ViewName(KindKey);

impl CheckedName for ViewName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        KindKey::parse(text).map(Self)
    }

    fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl From<KindKey> for ViewName {
    fn from(word: KindKey) -> Self {
        Self(word)
    }
}

impl fmt::Display for ViewName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Pattern: Value Object – the answer to a view the window does not offer.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ViewRefused {
    /// The view that was asked for.
    pub view: ViewName,
}

impl fmt::Display for ViewRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "view `{}` is not offered here", self.view)
    }
}

impl std::error::Error for ViewRefused {}

/// What a listener is told: the view that is shown now.
pub type ViewListener = Arc<dyn Fn(&ViewName) + Send + Sync>;

/// Pattern: State holder + Observer – the one active view of a window; menu, toolbar and components are told, never own it.
pub struct ViewChoice {
    views: Vec<ViewName>,
    state: Arc<Mutex<State>>,
}

struct State {
    current: ViewName,
    /// Counts the changes, so a telling that a later one overtook stops.
    turn: u64,
    listeners: Vec<(u64, ViewListener)>,
    next: u64,
}

impl ViewChoice {
    /// The choice among `views` (the `[[view]]` list of a description), showing `start`. A `start` the list lacks is put first:
    /// what is shown is always one of the views.
    #[must_use]
    pub fn new(mut views: Vec<ViewName>, start: ViewName) -> Self {
        if !views.contains(&start) {
            views.insert(0, start.clone());
        }
        Self {
            views,
            state: Arc::new(Mutex::new(State {
                current: start,
                turn: 0,
                listeners: Vec::new(),
                next: 0,
            })),
        }
    }

    /// The null object: only `view` is offered, so it never changes.
    #[must_use]
    pub fn fixed(view: ViewName) -> Self {
        Self::new(Vec::new(), view)
    }

    /// The view shown now.
    #[must_use]
    pub fn current(&self) -> ViewName {
        self.lock().current.clone()
    }

    /// The views offered, in the order given.
    #[must_use]
    pub fn views(&self) -> &[ViewName] {
        &self.views
    }

    /// Show `view`; every listener is told when it changed. A listener is told outside the lock and may call the choice again;
    /// when it shows another view, the listeners still waiting hear only that newer one.
    ///
    /// # Errors
    /// [`ViewRefused`] when `view` is not one of [`ViewChoice::views`]; nothing changes then.
    pub fn show(&self, view: &ViewName) -> Result<(), ViewRefused> {
        if !self.views.contains(view) {
            return Err(ViewRefused { view: view.clone() });
        }
        let (turn, listeners): (u64, Vec<ViewListener>) = {
            let mut state = self.lock();
            if state.current == *view {
                return Ok(());
            }
            state.current = view.clone();
            state.turn += 1;
            let listeners = state.listeners.iter().map(|(_, l)| Arc::clone(l)).collect();
            (state.turn, listeners)
        };
        for listener in listeners {
            if self.lock().turn != turn {
                break;
            }
            listener(view);
        }
        Ok(())
    }

    /// Tell `listener` whenever the view changes, until the returned [`Subscription`] is dropped.
    pub fn listen(&self, listener: ViewListener) -> Subscription {
        let id = {
            let mut state = self.lock();
            state.next += 1;
            let id = state.next;
            state.listeners.push((id, listener));
            id
        };
        // weak: the handle must not keep the choice alive
        let state = Arc::downgrade(&self.state);
        Subscription::new(move || {
            if let Some(state) = state.upgrade() {
                let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
                state.listeners.retain(|(at, _)| *at != id);
            }
        })
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl fmt::Debug for ViewChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ViewChoice")
            .field("views", &self.views)
            .field("current", &self.current())
            .finish_non_exhaustive()
    }
}

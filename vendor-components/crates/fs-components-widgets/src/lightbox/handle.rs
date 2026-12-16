//! The handle of a lightbox.
//!
//! Pattern: Facade + Observer — a clonable handle over the [`Viewer`]; no method returns a lock
//! guard; every step answers with an [`Outcome`], tells the callback and draws again.

use std::sync::{Arc, Mutex, PoisonError};

use super::bindings::{Bindings, Command};
use super::model::{Media, Outcome, Viewer};
use crate::keys::KeyEvent;
use crate::live::Live;
use crate::row_commands::{RowCommands, RowEvents, Rows};

/// Called with what every step did.
pub type OnOutcome = Arc<dyn Fn(&Outcome) + Send + Sync>;

/// The words of the box.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Labels {
    /// Button: previous.
    pub prev: String,
    /// Button: next.
    pub next: String,
    /// Button: close.
    pub close: String,
    /// Counter; `{}` twice: position, then number of items.
    pub counter: String,
    /// The picture is not there or cannot be opened.
    pub unavailable: String,
    /// The item is not a picture.
    pub not_a_picture: String,
    /// No items.
    pub empty: String,
}

impl Default for Labels {
    fn default() -> Self {
        let s = |t: &str| t.to_string();
        Self {
            prev: s("Previous"),
            next: s("Next"),
            close: s("Close"),
            counter: s("{} / {}"),
            unavailable: s("This picture cannot be shown."),
            not_a_picture: s("This item cannot be shown here."),
            empty: s("Nothing to show."),
        }
    }
}

struct Inner {
    viewer: Viewer,
    on_outcome: Option<OnOutcome>,
}

/// A lightbox. Cheap to clone; clones share the state.
#[derive(Clone)]
pub struct LightBox {
    shared: Arc<Mutex<Inner>>,
    pub(super) live: Live,
    pub(super) id: String,
    pub(super) bindings: Option<Bindings>,
    pub(super) labels: Labels,
    pub(super) closable: bool,
    rows: Option<Rows>,
}

impl LightBox {
    /// A box over `items`, at the first.
    pub fn new(items: Vec<Media>) -> Self {
        Self::over(Viewer::new(items))
    }

    /// A box over a prepared viewer (wrapping, say).
    pub fn over(viewer: Viewer) -> Self {
        Self {
            shared: Arc::new(Mutex::new(Inner {
                viewer,
                on_outcome: None,
            })),
            live: Live::new(),
            id: "fs-lightbox".into(),
            bindings: None,
            labels: Labels::default(),
            closable: true,
            rows: None,
        }
    }

    /// The element id (buttons are `<id>-prev`, `<id>-next`, `<id>-close`).
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    /// Take keys while the box has the keyboard, by these bindings.
    #[must_use]
    pub fn keys(mut self, bindings: Bindings) -> Self {
        self.bindings = Some(bindings);
        self
    }

    /// The words.
    #[must_use]
    pub fn labels(mut self, labels: Labels) -> Self {
        self.labels = labels;
        self
    }

    /// The box is a place of a layout, not something laid over it: no close button, and no key closes it.
    #[must_use]
    pub fn embedded(mut self) -> Self {
        self.closable = false;
        self
    }

    /// The picture shown is a record of the host: a click or Enter sends `activate`, a right click or the Menu key `menu`.
    #[must_use]
    pub fn rows(mut self, rows: Arc<dyn RowEvents>) -> Self {
        self.rows = Some(Rows(rows));
        self
    }

    /// The two words of the record shown (`None` without records or without items).
    pub(super) fn commands(&self, key: &str) -> Option<RowCommands> {
        let Rows(events) = self.rows.as_ref()?;
        let id = format!("{}-stage", self.id);
        Some(RowCommands::new(id, key, Arc::clone(events)))
    }

    /// Hear of every step.
    #[must_use]
    pub fn on_outcome(self, handler: OnOutcome) -> Self {
        self.lock().on_outcome = Some(handler);
        self
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn act(&self, f: impl FnOnce(&mut Viewer) -> Outcome) -> Outcome {
        let (outcome, handler) = {
            let mut inner = self.lock();
            (f(&mut inner.viewer), inner.on_outcome.clone())
        };
        if let (true, Some(handler)) = (outcome != Outcome::Ignored, handler) {
            handler(&outcome);
        }
        self.live.refresh();
        outcome
    }

    pub(super) fn read<T>(&self, f: impl FnOnce(&Viewer) -> T) -> T {
        f(&self.lock().viewer)
    }

    /// Key of the item shown.
    pub fn current_key(&self) -> Option<String> {
        self.read(|v| v.current().map(|m| m.key.clone()))
    }

    /// Position of the item shown and the number of items (counting from 1).
    pub fn position(&self) -> (usize, usize) {
        self.read(Viewer::position)
    }

    /// Replace the items.
    pub fn set_items(&self, items: Vec<Media>) {
        self.lock().viewer.set_items(items);
        self.live.refresh();
    }

    /// Show the item with this key.
    pub fn show(&self, key: &str) -> Outcome {
        self.act(|v| v.show(key))
    }

    /// Show the item with this key without telling anyone: somebody else chose it.
    pub(super) fn follow(&self, key: &str) {
        let moved = {
            let mut inner = self.lock();
            let old = inner.viewer.position();
            inner.viewer.show(key);
            old != inner.viewer.position()
        };
        if moved {
            self.live.refresh();
        }
    }

    /// Do one step.
    pub fn command(&self, command: Command) -> Outcome {
        self.act(|v| match command {
            Command::Next => v.forward(),
            Command::Prev => v.back(),
            Command::First => v.first(),
            Command::Last => v.last(),
            _ => Outcome::Closed,
        })
    }

    /// A key press: the words of the record shown first ([`RowCommands::key_press`]), then the bindings if there are any
    /// ([`Outcome::Ignored`] otherwise).
    pub fn press(&self, event: &KeyEvent) -> Outcome {
        if let Some(key) = self.current_key()
            && let Some(commands) = self.commands(&key)
            && commands.key_press(event) != crate::row_commands::Outcome::Nothing
        {
            return Outcome::Sent;
        }
        match self.bindings.as_ref().and_then(|b| b.command(event)) {
            Some(Command::Close) if !self.closable => Outcome::Ignored,
            Some(command) => self.command(command),
            None => Outcome::Ignored,
        }
    }
}

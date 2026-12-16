//! Pattern: Observer (polled) – what the host last put up and the view reads at its next draw; the view sends back only
//! "try again".

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use crate::Picture;

/// What the block shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    /// No picture yet.
    #[default]
    Loading,
    /// Pictures arrive.
    Running,
    /// The engine or the scene cannot be shown; the person may try again.
    Unavailable,
}

/// A label of an object, at its place on the picture (physical pixels of the picture).
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    /// The words, from the tree the module gave.
    pub text: String,
    /// Across.
    pub x: f32,
    /// Down.
    pub y: f32,
}

#[derive(Default)]
struct Shown {
    state: State,
    picture: Option<Arc<Picture>>,
    labels: Vec<Label>,
}

/// The shared place between host and view; cheap to clone, every clone is the same board.
#[derive(Clone, Default)]
pub struct Board {
    shown: Arc<Mutex<Shown>>,
    retry: Arc<AtomicBool>,
}

impl Board {
    fn lock(&self) -> std::sync::MutexGuard<'_, Shown> {
        self.shown.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What the block shows now.
    pub fn state(&self) -> State {
        self.lock().state
    }

    /// The picture to draw.
    pub fn picture(&self) -> Option<Arc<Picture>> {
        self.lock().picture.clone()
    }

    /// The labels of that picture.
    pub fn labels(&self) -> Vec<Label> {
        self.lock().labels.clone()
    }

    /// The person asks to open the scene again.
    pub fn ask_retry(&self) {
        self.retry.store(true, Ordering::SeqCst);
    }

    pub(crate) fn take_retry(&self) -> bool {
        self.retry.swap(false, Ordering::SeqCst)
    }

    pub(crate) fn put_picture(&self, picture: Picture) {
        let mut shown = self.lock();
        shown.picture = Some(Arc::new(picture));
        shown.state = State::Running;
    }

    pub(crate) fn put_labels(&self, labels: Vec<Label>) {
        self.lock().labels = labels;
    }

    /// Leave the running state: the old picture and its labels go away.
    pub(crate) fn clear(&self, state: State) {
        let mut shown = self.lock();
        *shown = Shown {
            state,
            ..Shown::default()
        };
    }
}

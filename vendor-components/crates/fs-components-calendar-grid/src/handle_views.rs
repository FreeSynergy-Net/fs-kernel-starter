//! The part of [`CalendarGrid`] that deals with the view choice: follow it, tell it, offer its modes.
//!
//! Pattern: Observer – the grid keeps a copy of the shown mode and hears every change of the one [`ViewChoice`].

use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};

use fs_components_core::view_choice::ViewChoice;

use crate::handle::CalendarGrid;
use crate::model::Mode;

impl CalendarGrid {
    /// Show what `views` says, now and after every change (the choice of the window). A view this grid cannot draw is not its
    /// own: the grid stays as it is.
    #[must_use]
    pub fn following(mut self, views: Arc<ViewChoice>) -> Self {
        if let Some(mode) = Mode::of(&views.current()) {
            self.lock().set_mode(mode);
        }
        self.views = views;
        self.listening()
    }

    pub(crate) fn listening(mut self) -> Self {
        let (state, due, live) = (
            Arc::clone(&self.state),
            Arc::clone(&self.start_due),
            self.live,
        );
        self.heard = Arc::new(self.views.listen(Arc::new(move |view| {
            let Some(mode) = Mode::of(view) else { return };
            state
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .set_mode(mode);
            due.store(true, Ordering::Relaxed);
            live.refresh();
        })));
        self
    }

    /// The modes the reader can switch to: those of the grid that the choice offers.
    pub(crate) fn offered_modes(&self) -> impl Iterator<Item = Mode> + '_ {
        Mode::all()
            .iter()
            .copied()
            .filter(|m| self.views.views().contains(&m.view_name()))
    }

    /// Switch to month, week, day or agenda: the view choice is told, the grid hears it. A mode the choice does not offer
    /// changes nothing.
    pub fn set_mode(&self, mode: Mode) {
        if self.views.show(&mode.view_name()).is_err() {
            return;
        }
        // also when the mode was already shown: the axis goes back to its start
        self.lock().set_mode(mode);
        self.restart_axis();
        self.live.refresh();
    }
}

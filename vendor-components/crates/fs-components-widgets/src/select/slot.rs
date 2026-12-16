//! The key under which Blinc keeps the state of a list (what is chosen, whether it is open, the search) of one select.
//!
//! Pattern: Object Pool — a number per select, given back when it is gone, so that the keys Blinc keeps stay as few as the
//! selects that live at one time and two selects with the same id never share a list. A number given out again starts closed with
//! an empty search.

use std::sync::{Mutex, PoisonError};

use blinc_core::BlincContextState;
use blinc_layout::widgets::text_input::text_input_data;

/// The numbers given back, and the next one never given.
static POOL: Mutex<(Vec<u64>, u64)> = Mutex::new((Vec::new(), 0));

/// A number of the pool.
pub(super) struct Slot(u64);

impl Slot {
    /// The key Blinc's state is kept under.
    pub(super) fn key(&self) -> String {
        format!("fs-select-several-{}", self.0)
    }

    /// Blinc keeps "open" and the search under the key (the names are those of `cn::combobox`): the select before this one must
    /// not hand them on.
    fn start_fresh(&self) {
        if !BlincContextState::is_initialized() {
            return;
        }
        let (context, key) = (BlincContextState::get(), self.key());
        context
            .use_signal_keyed(&format!("{key}_open"), || false)
            .set(false);
        context
            .use_signal_keyed(&format!("{key}_search_query"), String::new)
            .set(String::new());
        let search = context.use_signal_keyed(&format!("{key}_search"), text_input_data);
        if let Some(search) = search.try_get() {
            let mut data = search.lock().unwrap_or_else(PoisonError::into_inner);
            data.value.clear();
            data.cursor = 0;
        }
    }
}

impl Default for Slot {
    fn default() -> Self {
        let (number, used) = {
            let mut pool = POOL.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(number) = pool.0.pop() {
                (number, true)
            } else {
                pool.1 += 1;
                (pool.1, false)
            }
        };
        let slot = Self(number);
        if used {
            slot.start_fresh();
        }
        slot
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        POOL.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .0
            .push(self.0);
    }
}

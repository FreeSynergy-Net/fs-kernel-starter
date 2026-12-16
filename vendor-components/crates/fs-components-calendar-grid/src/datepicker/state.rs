//! The state of the compact month of a date picker.
//!
//! Pattern: Value object functions — values and names in, a state out; no Blinc, nothing remembered.

use fs_components_words::DateNames;

use crate::Day;
use crate::model::{Mode, Slot, Variant};
use crate::names::week_start;
use crate::state::GridState;

/// The state of the small month: the month of `value` (else of `today`, else of `fallback`), the cell of `value` chosen.
pub fn seed(
    value: Option<Day>,
    today: Option<Day>,
    fallback: Day,
    dates: &dyn DateNames,
) -> GridState {
    let mut state = GridState::new(Mode::Month, value.or(today).unwrap_or(fallback));
    state.variant = Variant::Compact;
    state.today = today;
    state.week_start = week_start(dates);
    state.slot = value.map(|day| Slot { day, minute: None });
    state
}

/// Put the small month on `value` (a typed or chosen date): its month is shown, its cell chosen.
pub fn follow(state: &mut GridState, value: Day) {
    state.anchor = value;
    state.slot = Some(Slot {
        day: value,
        minute: None,
    });
}

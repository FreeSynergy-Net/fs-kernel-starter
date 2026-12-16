//! The small month a date input opens: what it needs, what it tells.
//!
//! Pattern: Strategy (port) — the date picker is made with one kind of small month; the grid crate brings it, so this crate
//! stands below the grid and never draws a month itself.

use std::sync::Arc;

use blinc_layout::div::Div;
use fs_components_fields::{Look, Say};
use fs_components_words::{DateNames, Locale};

use crate::Day;

/// What a small month is opened with.
///
/// Pattern: Parameter Object.
pub struct MonthSetup<'a> {
    /// The chosen date.
    pub value: Option<Day>,
    /// The day marked as today.
    pub today: Option<Day>,
    /// The look.
    pub look: Look,
    /// The sentences of the host, asked first.
    pub say: Arc<dyn Say>,
    /// The reader's language.
    pub locale: &'a Locale,
    /// The names of weekdays and months.
    pub dates: Arc<dyn DateNames>,
}

/// Strategy: what a small month tells.
pub trait MonthEvents: Send + Sync {
    /// The reader chose `day` (a click, or Enter on the cell the arrows walked to).
    fn picked(&self, day: Day);
    /// The shown month moved to `anchor` (page keys, buttons).
    fn paged(&self, anchor: Day);
}

/// Strategy: one kind of small month in the popover of a date input. Cheap to clone; clones are the same month.
pub trait SmallMonth: Clone + Send + Sync + 'static {
    /// The id of the element that takes the keyboard when the month opens.
    const KEYBOARD_ID: &'static str;
    /// A month on the date of `setup`.
    fn open(setup: MonthSetup<'_>, events: Arc<dyn MonthEvents>) -> Self;
    /// Show the month of `day` and mark its cell.
    fn go_to(&self, day: Day);
    /// Draw the month again.
    fn redraw(&self);
    /// The element.
    fn element(&self, width: f32, height: f32) -> Div;
}

//! The whole grid: toolbar and the body of the mode.
//!
//! Pattern: View function — asks the source for the shown range, then the mode builds its body.

use super::toolbar;
use blinc_layout::div::{Div, div};

use crate::handle::CalendarGrid;

/// The whole grid (toolbar and body) in `width` x `height`, built from the state now.
pub fn grid(g: &CalendarGrid, width: f32, height: f32) -> Div {
    let state = g.snapshot();
    let days = state.days();
    let (first, last) = (days[0], days[days.len() - 1]);
    let items = g.source.items(first, last);
    let mini = state.is_mini();
    let bar = if mini { 0.0 } else { toolbar::height(g, width) };
    let body_h = (height - bar).max(0.0);
    let body = state.mode.object().body(g, &items, width, body_h);
    let root = div().flex_col().w(width).h(height);
    // The small calendar has no toolbar: no title, no mode buttons (the host navigates by the handle and the keys).
    if mini {
        root.child(body)
    } else {
        root.child(toolbar::toolbar(g)).child(body)
    }
}

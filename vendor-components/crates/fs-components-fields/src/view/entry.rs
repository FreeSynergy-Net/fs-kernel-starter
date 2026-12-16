//! The entries that are not a plain text field: the switch of a yes/no type and a number field with its arrows.
//!
//! Pattern: Adapter over the `Switch` of the controls and over Blinc's `text_input` (the number field itself is built in
//! `input.rs`; Blinc's `cn::number_input` is not used: its value is an `f64`, which loses a 64-bit integer above 2^53, its heights
//! are fixed at three sizes, and it sets no ARIA role). The role `spinbutton` sits on the element around the field, because a
//! Blinc `text_input` takes no attribute; `aria-valuenow` is the text at the time the form was drawn.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_styles::Glyph;

use super::Look;
use super::input::Inner;
use crate::controls::{Switch, SwitchState};

/// The part `i` of a yes/no type: a switch with the words `label.flag.flag`; flipping it answers.
pub(super) fn switch_row(inner: &Arc<Inner>, i: usize) -> Div {
    let name = inner.name.as_deref().unwrap_or("flag");
    let on = Arc::clone(inner);
    let yes = inner.parts()[i] == "true";
    let switch = Switch::new(&inner.say.say("label.flag.flag"))
        .id(&format!("{name}-flag"))
        .state_is(if yes {
            SwitchState::On
        } else {
            SwitchState::Off
        })
        .on_change(move |state| on.answered(state == SwitchState::On));
    div().child(switch.build())
}

/// `cell` (the field in its row) as a spinbutton with the arrows beside it: role, the declared range, the number at the time
/// of drawing. The arrows are for the pointer only (no tab stop): the keyboard has Up and Down in the field itself.
pub(super) fn number_wrap(inner: &Arc<Inner>, i: usize, cell: Div, signed: bool) -> Div {
    let id = inner.name.as_deref();
    let now = inner.parts()[i].clone();
    let mut wrap = div().attr("role", "spinbutton");
    if let Some(id) = id {
        wrap = wrap.id(format!("{id}-spin"));
    }
    if let Some(min) = inner.steps.min.or((!signed).then_some(0.0)) {
        wrap = wrap.attr("aria-valuemin", min.to_string());
    }
    if let Some(max) = inner.steps.max {
        wrap = wrap.attr("aria-valuemax", max.to_string());
    }
    if !now.trim().is_empty() {
        wrap = wrap.attr("aria-valuenow", now.trim());
    }
    wrap.flex_row()
        .items_center()
        .gap_px(inner.look.style.spacing.xs)
        .w_full()
        .flex_grow_value(1.0)
        .min_w(0.0)
        .child(cell)
        .child(arrows(inner, i))
}

/// Up over down, together as high as the field.
fn arrows(inner: &Arc<Inner>, i: usize) -> Div {
    let s = inner.look.style;
    let pal = inner.look.palette();
    let half = s.heights.control / 2.0;
    let arrow = |part: &str, glyph: Glyph, delta: i32| {
        let on = Arc::clone(inner);
        let mut button = div()
            .class("fs-field-step")
            .attr("aria-hidden", "true")
            .flex_row()
            .items_center()
            .justify_center()
            .w(s.heights.control)
            .h(half)
            .cursor_pointer()
            .on_click(move |_| on.step(i, delta))
            .child(inner.look.icon(glyph, Some(half), pal.text));
        if let Some(name) = &inner.name {
            button = button.id(format!("{name}-{part}"));
        }
        button
    };
    div()
        .flex_col()
        .flex_shrink_0()
        .rounded(s.radii.control)
        .border(1.0, Look::color(pal.border))
        .bg(Look::color(pal.field))
        .child(arrow("up", Glyph::ChevronUp, 1))
        .child(arrow("down", Glyph::Down, -1))
}

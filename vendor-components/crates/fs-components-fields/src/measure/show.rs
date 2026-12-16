//! Display and cell of a measure: the amount and the unit written beside it.
//!
//! Pattern: Adapter over Blinc's row and text elements; the unit is named by a text object key `unit.<canonical>` through [`Say`]
//! (define once, ADR 0057); a unit nobody has named is written as its own code, never dropped.

use blinc_layout::div::div;
use fs_types::{Measure, UnitRef};

use crate::view::{Look, Say};

/// The word for `unit`: the sentence of `unit.<canonical>`, else the code (`EUR`, `KGM`) it stands for.
pub fn unit_label(unit: &UnitRef, say: &dyn Say) -> String {
    let canonical = unit.canonical();
    let key = format!("unit.{canonical}");
    let said = say.say(&key);
    if said == key {
        canonical
            .split_once(':')
            .map_or(canonical.clone(), |(_, code)| code.to_owned())
    } else {
        said
    }
}

/// The measure in one line: `12.50 EUR` (`12,50 EUR` in German). The amount is written in the number format of `say` (the decimal itself is exact; only its separator is the language's).
pub fn measure_text(measure: &Measure, say: &dyn Say) -> String {
    format!(
        "{} {}",
        say.number_format().show(&measure.value),
        unit_label(&measure.unit, say)
    )
}

/// The display component: caption, then the measure.
pub fn measure_display(
    measure: &Measure,
    look: &Look,
    say: &dyn Say,
) -> impl fs_components_widgets::Element + use<> {
    let (s, pal) = (look.style, look.palette());
    div()
        .class("fs-measure-display")
        .flex_col()
        .gap_px(s.spacing.xs)
        .child(look.text(say.say("field.measure"), s.text.caption, pal.text_weak))
        .child(
            div()
                .flex_row()
                .items_center()
                .gap_px(s.spacing.xs)
                .child(look.text(
                    say.number_format().show(&measure.value),
                    s.text.body,
                    pal.text,
                ))
                .child(look.text(unit_label(&measure.unit, say), s.text.body, pal.text_weak)),
        )
}

/// The cell component: the measure on one line, the height of a row (dense: the style's dense row).
pub fn measure_cell(
    measure: &Measure,
    look: &Look,
    say: &dyn Say,
    dense: bool,
) -> impl fs_components_widgets::Element + use<> {
    let (s, pal) = (look.style, look.palette());
    let height = if dense {
        s.heights.row_dense
    } else {
        s.heights.row
    };
    div()
        .class("fs-measure-cell")
        .flex_row()
        .items_center()
        .h(height)
        .padding_x_px(s.spacing.s)
        .overflow_clip()
        .child(look.text(measure_text(measure, say), s.text.body, pal.text))
}

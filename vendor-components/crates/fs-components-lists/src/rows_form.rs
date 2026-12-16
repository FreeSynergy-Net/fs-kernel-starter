//! The form `rows` read as columns and cells: the one place that maps the channels to the columns of `table` and `grid`.
//!
//! The first column is the channel `label`, then one column per field of the channel `columns`, then the channel `state` as the
//! last column. A cell holds the values of ITS field (found by the path of the value, never by position): several values are
//! several lines in the cell, none is `""`. The head of a column is the word of the field (`FieldInfo.label`, from the type
//! catalog of the module), else the name of the field.
//!
//! Pattern: Adapter (rows by channel in, columns and cells out) – one function for every view of `rows`, so no view keeps a copy.

use fs_components_core::form_read::{FieldInfo, FormInput};
use fs_components_core::form_view::prelude::*;
use fs_components_core::referent::ShownText;

use crate::grid::Column;

/// The words of the head of a column of a channel (`label`, `state`): the host's sentence for `channel.<name>`, else the name.
fn channel_head(ctx: &DrawCtx, name: &str) -> String {
    let key = format!("channel.{name}");
    said_or((ctx.say)(&key), &key, name)
}

/// The columns of `input` and, per row, its key and cells (one cell per column).
///
/// Superseded (H-1 W4c): the views read their rows through `ListBinding::legacy_rows`, which calls this only as the fallback for a
/// form the binding refuses. No other crate calls it; the in-crate callers are the binding and the tests. Not `#[deprecated]` so the
/// binding needs no `allow`; it goes when the fallback goes (card in CHECKLIST.md).
pub(crate) fn columns_and_cells(
    input: &FormInput,
    ctx: &DrawCtx,
) -> (Vec<Column>, Vec<(String, Vec<String>)>) {
    let fields: &[FieldInfo] = input.channel("columns").map_or(&[], |c| &c.fields);
    // the channel `state` (the mark of a row, e.g. a level) is the last column, named by its field
    let state: Option<&FieldInfo> = input.channel("state").and_then(|c| c.fields.first());
    let mut cols = vec![Column::new("label", channel_head(ctx, "label"))];
    cols.extend(
        fields
            .iter()
            .map(|f| Column::new(f.name.as_str(), f.shown(&*ctx.say))),
    );
    cols.extend(
        state
            .iter()
            .map(|f| Column::new(f.name.as_str(), f.shown(&*ctx.say))),
    );
    let rows = input
        .rows
        .iter()
        .map(|r| {
            let mut cells = vec![r.label_in("label", &*ctx.say)];
            cells.extend(fields.iter().map(|f| {
                let shown = r.field_shown("columns", &f.name, &*ctx.say);
                let lines: Vec<&str> = shown.iter().map(ShownText::as_str).collect();
                lines.join("\n")
            }));
            if state.is_some() {
                let state = r.first_shown("state", &*ctx.say);
                cells.push(state.map(ShownText::into_string).unwrap_or_default());
            }
            (r.key.clone(), cells)
        })
        .collect();
    (cols, rows)
}

/// The room the `count` columns share in `width`: the whole width, but never below 80 per column.
pub(crate) fn rows_room(width: f32, count: usize) -> f32 {
    width.max(80.0 * f32::from(u8::try_from(count).unwrap_or(u8::MAX)))
}

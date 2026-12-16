//! The rows of the legacy views (table, tree) read THROUGH the binding.
//!
//! Pattern: Adapter (Strangler Fig, W4) – the old views keep their strings and their drawing; what they show is the text the list
//! binding checked. A form the binding refuses (a key that is no item, one key twice, a cell the kind `text` refuses) is NOT
//! refused here: the old views never refused it and showed every row, so they keep the plain columns and cells (the legacy
//! behaviour; card in CHECKLIST.md "legacy rows the binding refuses").

use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::DrawCtx;
use fs_components_form::component::{Content, ShownValue};

use super::rows_model::model_of;
use super::{ListBinding, ListModel};
use crate::grid::Column;
use crate::rows_form::columns_and_cells;

/// Pattern: Value Object – the columns of a form `rows` and per row its key and its cells (one cell per column).
pub(crate) struct LegacyRows {
    pub(crate) columns: Vec<Column>,
    pub(crate) rows: Vec<(String, Vec<String>)>,
}

impl ListBinding {
    /// The columns and cells of `input` as the binding shows them; the plain ones if the binding refuses the form.
    pub(crate) fn legacy_rows(input: &FormInput, ctx: &DrawCtx) -> LegacyRows {
        let (columns, plain) = columns_and_cells(input, ctx);
        let rows = match model_of(input, ctx) {
            Ok(model) if model.items().len() == input.rows.len() => read_back(&model, input),
            _ => plain,
        };
        LegacyRows { columns, rows }
    }
}

/// The key of every row of the form with the cells of its item (the model keeps the order of the rows).
fn read_back(model: &ListModel, input: &FormInput) -> Vec<(String, Vec<String>)> {
    input
        .rows
        .iter()
        .zip(model.items())
        .map(|(row, item)| (row.key.clone(), cells(item.value())))
        .collect()
}

/// The text of the cells of an item: several lines are joined by a line break, none is empty.
fn cells(whole: &ShownValue) -> Vec<String> {
    match &whole.content {
        Content::Whole(parts) => parts.iter().map(|p| text(&p.value.content)).collect(),
        other => vec![text(other)],
    }
}

fn text(content: &Content) -> String {
    match content {
        Content::Leaf(leaf) => leaf.as_str().to_owned(),
        Content::Many(many) => many.iter().map(text).collect::<Vec<_>>().join("\n"),
        _ => String::new(),
    }
}

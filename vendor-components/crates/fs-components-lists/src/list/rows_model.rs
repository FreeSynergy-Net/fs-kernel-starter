//! The form `rows` read as the model of a list.
//!
//! Pattern: Adapter (channels in, `ShownValue` items out) – the cells come from the one mapping of the form (`rows_form`, shared
//! with table and grid); here the text of a cell is checked ONCE by the value kind `text` and becomes a leaf, so the list never
//! holds a bare string. A cell with several values (lines) becomes `Many`, an empty cell `Missing`.

use fs_components_commands::TextKey;
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::DrawCtx;
use fs_components_form::component::{Content, ShownPart, ShownValue};
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::{BasicKind, Canonical, PartName, ValueKindName, Written};
use fs_types::{BasicType, TypeProblem};

use super::{ListItem, ListModel, PartSpec, RowsRefused};
use crate::rows_form::columns_and_cells;

/// The value kind of a cell: text.
fn text_kind() -> Option<ValueKindName> {
    ValueKindName::basic(BasicType::Text)
}

/// A line of a cell as a checked leaf.
fn leaf(line: &str) -> Result<Canonical, TypeProblem> {
    BasicKind::of(BasicType::Text).map_or(Err(TypeProblem::Character), |kind| {
        fs_types::ValueKind::check(kind, &Written::new(line))
    })
}

/// The content of a cell: none, one line, or several.
fn content(cell: &str) -> Result<Content, RowsRefused> {
    let lines: Vec<&str> = cell.lines().filter(|l| !l.is_empty()).collect();
    let mut leaves = lines
        .iter()
        .map(|l| {
            leaf(l)
                .map(Content::Leaf)
                .map_err(|_| RowsRefused::CellNotText)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(match leaves.len() {
        0 => Content::Missing,
        1 => leaves.remove(0),
        _ => Content::Many(leaves),
    })
}

/// The name of the part of column `index` named `key`: the word of the field when it is a part name, else its place.
fn part_name(key: &str, index: usize) -> Result<PartName, TypeProblem> {
    PartName::parse(key).or_else(|_| PartName::parse(&format!("column{index}")))
}

/// The key of the text that names a column: the word of its field, else the name of the channel.
fn label_key(input: &FormInput, key: &str) -> TextKey {
    let field = ["columns", "state"]
        .iter()
        .filter_map(|channel| input.channel(channel))
        .flat_map(|channel| channel.fields.iter())
        .find(|field| field.name == key && !field.label.is_empty());
    field.map_or_else(
        || TextKey::new(format!("channel.{key}")),
        |field| TextKey::new(field.label.clone()),
    )
}

/// The list model of `input`: one part per column, one item per row (a whole of the cells of that row).
///
/// # Errors
/// [`RowsRefused`]: a row key that names no item, a cell the kind `text` refuses, or one key on two rows.
pub(super) fn model_of(input: &FormInput, ctx: &DrawCtx) -> Result<ListModel, RowsRefused> {
    let (columns, rows) = columns_and_cells(input, ctx);
    let kind = text_kind().ok_or(RowsRefused::CellNotText)?;
    let names = columns
        .iter()
        .enumerate()
        .map(|(i, c)| part_name(&c.key, i).map_err(|_| RowsRefused::CellNotText))
        .collect::<Result<Vec<_>, _>>()?;
    let parts = columns
        .iter()
        .zip(&names)
        .map(|(c, name)| PartSpec::new(name.clone(), kind.clone(), label_key(input, &c.key)))
        .collect();
    let mut items = Vec::new();
    for (key, cells) in &rows {
        let key = super::keys::item_key(key).ok_or(RowsRefused::KeyNotAnItem)?;
        let mut shown = Vec::new();
        for (name, cell) in names.iter().zip(cells) {
            shown.push(ShownPart {
                name: name.clone(),
                value: ShownValue {
                    kind: kind.clone(),
                    content: content(cell)?,
                },
            });
        }
        let value = ShownValue {
            kind: kind.clone(),
            content: Content::Whole(shown),
        };
        items.push(ListItem::new(key, value));
    }
    ListModel::new(parts, items).map_err(|_| RowsRefused::KeyTwice)
}

//! How a column shows, edits and reads its cells.
//!
//! Pattern: Strategy — one object per kind of column behind [`CellKind`]; a new kind is a new object, the table stays as it is. The
//! drawing is reused: display is `Mode::Display`'s cell component, edit is `Mode::Input`'s input component; nothing is drawn here.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_types::{Measure, PartName};

use super::{CellValue, KindValue};
use crate::measure::{MeasureInput, UnitSource, measure_cell};
use crate::view::{FieldInput, Look, Say};
use crate::{Kind, Mode, Problem, cell};

/// The input of one cell in edit mode.
pub trait CellEditor: Send + Sync {
    /// The input component (`Mode::Input`).
    fn build(&self) -> Div;
    /// What was typed, as the column's value: `Ok(None)` while nothing is typed.
    ///
    /// # Errors
    /// What is wrong with the typed parts.
    fn read(&self) -> Result<Option<CellValue>, Problem>;
}

/// One kind of column.
pub trait CellKind: Send + Sync {
    /// Which mode a cell is shown in at rest.
    fn mode(&self) -> Mode;
    /// Whether the cell may be edited.
    fn editable(&self) -> bool {
        self.mode() != Mode::Display
    }
    /// The cell at rest, showing `value`.
    fn show(&self, value: Option<&CellValue>, look: &Look, say: &dyn Say) -> Div;
    /// The input, started with `value`.
    fn editor(
        &self,
        value: Option<&CellValue>,
        look: Look,
        say: Arc<dyn Say>,
    ) -> Arc<dyn CellEditor>;
}

/// A column of one field kind (text, date, link ...).
#[derive(Clone, Copy)]
pub struct TextCell(pub Kind);

struct TextEditor {
    kind: Kind,
    input: FieldInput,
}

impl CellEditor for TextEditor {
    fn build(&self) -> Div {
        div().child(self.input.build())
    }

    fn read(&self) -> Result<Option<CellValue>, Problem> {
        let parts = self.input.parts();
        let field = self.kind.field();
        if crate::field::is_blank(&parts) {
            return Ok(None);
        }
        if let Some(problem) = field.problem(&parts) {
            return Err(problem);
        }
        let canonical = field.join(&field.settle(&parts));
        Ok(Some(CellValue::Kind(KindValue::new(self.kind, canonical))))
    }
}

fn parts_of(kind: Kind, value: Option<&CellValue>) -> Vec<String> {
    match value {
        Some(CellValue::Kind(v)) if v.kind() == kind => kind.field().split(v.canonical()),
        _ => Vec::new(),
    }
}

impl CellKind for TextCell {
    fn mode(&self) -> Mode {
        Mode::Input
    }

    fn show(&self, value: Option<&CellValue>, look: &Look, _say: &dyn Say) -> Div {
        div().child(cell(self.0, &parts_of(self.0, value), look, false))
    }

    fn editor(
        &self,
        value: Option<&CellValue>,
        look: Look,
        say: Arc<dyn Say>,
    ) -> Arc<dyn CellEditor> {
        let input = FieldInput::new(self.0, look, say).typed(parts_of(self.0, value));
        Arc::new(TextEditor {
            kind: self.0,
            input,
        })
    }
}

/// A column of measures (an amount and its unit); the units come from the source.
#[derive(Clone)]
pub struct MeasureCell(pub Arc<dyn UnitSource>);

struct MeasureEditor(MeasureInput);

impl CellEditor for MeasureEditor {
    fn build(&self) -> Div {
        div().child(self.0.build())
    }

    fn read(&self) -> Result<Option<CellValue>, Problem> {
        self.0.measure().map(|m| m.map(CellValue::Measure))
    }
}

fn measure_of(value: Option<&CellValue>) -> Option<&Measure> {
    match value {
        Some(CellValue::Measure(m)) => Some(m),
        _ => None,
    }
}

impl CellKind for MeasureCell {
    fn mode(&self) -> Mode {
        Mode::Input
    }

    fn show(&self, value: Option<&CellValue>, look: &Look, say: &dyn Say) -> Div {
        match measure_of(value) {
            Some(m) => div().child(measure_cell(m, look, say, false)),
            None => div(),
        }
    }

    fn editor(
        &self,
        value: Option<&CellValue>,
        look: Look,
        say: Arc<dyn Say>,
    ) -> Arc<dyn CellEditor> {
        let mut input = MeasureInput::new(look, say, Arc::clone(&self.0));
        if let Some(m) = measure_of(value) {
            input = input.value(m);
        }
        Arc::new(MeasureEditor(input))
    }
}

/// A column that is only read (`Mode::Display`); it never goes to edit. Shows the cell of the inner kind.
#[derive(Clone)]
pub struct ReadOnlyCell(pub Arc<dyn CellKind>);

impl CellKind for ReadOnlyCell {
    fn mode(&self) -> Mode {
        Mode::Display
    }

    fn show(&self, value: Option<&CellValue>, look: &Look, say: &dyn Say) -> Div {
        self.0.show(value, look, say)
    }

    fn editor(
        &self,
        value: Option<&CellValue>,
        look: Look,
        say: Arc<dyn Say>,
    ) -> Arc<dyn CellEditor> {
        self.0.editor(value, look, say)
    }
}

/// One column: its field, its label (a text object key) and its kind.
#[derive(Clone)]
pub struct EditColumn {
    /// The field the column shows.
    pub field: PartName,
    /// The text object key of the head.
    pub label: String,
    /// How the cells work.
    pub kind: Arc<dyn CellKind>,
}

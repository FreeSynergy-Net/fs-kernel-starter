//! The table as an element.
//!
//! Pattern: Builder — described by chained calls, drawn by `build`; it holds no state after that.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;

use crate::Element;
use crate::fit::Columns;
use crate::grid::Column;
use crate::list_view::FIRST_CELL_MARK_ROOM;
use crate::live::Live;
use fs_components_core::actor_mark::Mark;
use fs_components_core::actor_mark::beside;
use fs_components_core::row_commands::{RowCommands, RowEvents};

/// How wide a column is unless told otherwise, in pixels.
const COLUMN_WIDTH: f32 = 140.0;

/// The keys of the rows, who is told, and what draws the mark again.
#[derive(Clone)]
struct Records {
    keys: Vec<String>,
    events: Arc<dyn RowEvents>,
    live: Live,
}

/// A table of columns and rows of text.
#[must_use]
pub struct Table {
    id: String,
    caption: Option<String>,
    name: Option<String>,
    cols: Vec<Column>,
    rows: Vec<Vec<String>>,
    row_headers: bool,
    of: Option<(usize, usize)>,
    width: f32,
    records: Option<Records>,
    marks: Vec<Option<Mark>>,
    fitted: Option<Columns>,
}

impl Table {
    /// A table of these columns and rows (one `Vec` of cells per row). Ids: `<id>`, `<id>-caption`, `<id>-row-<index>`.
    pub fn new(cols: Vec<Column>, rows: Vec<Vec<String>>) -> Self {
        Self {
            id: "table".to_owned(),
            caption: None,
            name: None,
            cols,
            rows,
            row_headers: false,
            of: None,
            width: COLUMN_WIDTH,
            records: None,
            marks: Vec::new(),
            fitted: None,
        }
    }

    /// The prefix of the ids.
    pub fn id(mut self, id: &str) -> Self {
        id.clone_into(&mut self.id);
        self
    }

    /// A visible caption; it also names the table (`aria-labelledby`).
    pub fn caption(mut self, caption: &str) -> Self {
        self.caption = Some(caption.to_owned());
        self
    }

    /// A name for a table without a caption (`aria-label`).
    pub fn name(mut self, name: &str) -> Self {
        self.name = Some(name.to_owned());
        self
    }

    /// The first cell of every row names the row (`rowheader`).
    pub fn row_headers(mut self) -> Self {
        self.row_headers = true;
        self
    }

    /// The table shows a part of a larger one of `rows` rows and `cols` columns (`aria-rowcount`, `aria-colcount`).
    pub fn of(mut self, rows: usize, cols: usize) -> Self {
        self.of = Some((rows, cols));
        self
    }

    /// How wide a column is, in pixels.
    pub fn column_width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The rows are records with these keys (one per row, same order): a click tells `activate`, a right click `menu`, the row the
    /// owner says is chosen is marked, and `live` draws the table again. A table has no keys of its own (a table that is walked is
    /// `grid`).
    pub fn rows_of(mut self, keys: Vec<String>, events: Arc<dyn RowEvents>, live: Live) -> Self {
        self.records = Some(Records { keys, events, live });
        self
    }

    /// The marks behind the first cell of the rows, one per row in the same order (`None` = no mark).
    pub fn marked(mut self, marks: Vec<Option<Mark>>) -> Self {
        self.marks = marks;
        self
    }

    /// Columns as wide as their words ask for, together `room` pixels (instead of one width for all).
    pub(crate) fn fitted_to(mut self, room: f32) -> Self {
        let marked = self.marks.iter().any(Option::is_some);
        let lead = if marked { FIRST_CELL_MARK_ROOM } else { 0.0 };
        let heads = self.cols.iter().map(|c| c.label.as_str());
        let rows: Vec<&[String]> = self.rows.iter().map(Vec::as_slice).collect();
        self.fitted = Some(Columns::of(heads, &rows, lead, room));
        self
    }

    /// `words` as column `c` shows them.
    fn shown(&self, c: usize, words: &str, marked: bool) -> String {
        self.fitted
            .as_ref()
            .map_or_else(|| words.to_owned(), |f| f.words(c, words, marked))
    }

    /// Row `row` as a record, when the table was given records.
    fn record(&self, r: usize, row: Div) -> Div {
        let Some(records) = &self.records else {
            return row;
        };
        let Some(key) = records.keys.get(r) else {
            return row;
        };
        let id = format!("{}-row-{r}", self.id);
        let commands = RowCommands::new(id, key.clone(), Arc::clone(&records.events));
        let (menu, live) = (commands.clone(), records.live);
        let row = if records.events.is_chosen(key) {
            row.class("fs-table-row-selected")
                .attr("aria-selected", "true")
        } else {
            row
        };
        row.on_click(move |ctx| {
            if ctx.mouse_button != 2 {
                let _ = commands.activate();
                live.refresh_now();
            }
        })
        .on_right_click(move |ctx| {
            let _ = menu.menu_at((ctx.mouse_x, ctx.mouse_y));
            live.refresh_now();
        })
    }

    /// The table, to place in a layout.
    pub fn build(&self) -> impl Element + use<> {
        let mut root = div().id(&self.id).class("fs-table").attr("role", "table");
        let caption_id = format!("{}-caption", self.id);
        if self.caption.is_some() {
            root = root.attr("aria-labelledby", &caption_id);
        } else if let Some(name) = &self.name {
            root = root.attr("aria-label", name);
        }
        if let Some((rows, cols)) = self.of {
            // the head is a row of its own
            root = root
                .attr("aria-rowcount", (rows + 1).to_string())
                .attr("aria-colcount", cols.to_string());
        }
        if let Some(caption) = &self.caption {
            root = root.child(
                div()
                    .id(caption_id)
                    .class("fs-table-caption")
                    .child(text(caption.clone())),
            );
        }
        let mut head = div().class("fs-table-head").attr("role", "row");
        for (c, col) in self.cols.iter().enumerate() {
            head = head.child(self.cell(
                format!("{}-head-{c}", self.id),
                &col.label,
                "columnheader",
                "fs-table-headcell-text",
                c,
            ));
        }
        root = root.child(div().attr("role", "rowgroup").child(head));
        let mut body = div().attr("role", "rowgroup").flex_col();
        for (r, cells) in self.rows.iter().enumerate() {
            let mut row = div()
                .id(format!("{}-row-{r}", self.id))
                .class("fs-table-row")
                .attr("role", "row");
            for c in 0..self.cols.len() {
                let words = cells.get(c).map_or("", String::as_str);
                let id = format!("{}-cell-{r}-{c}", self.id);
                let (role, class) = if c == 0 && self.row_headers {
                    ("rowheader", "fs-table-rowhead-text")
                } else {
                    ("cell", "fs-table-cell-text")
                };
                let mark = self
                    .marks
                    .get(r)
                    .and_then(Option::as_ref)
                    .filter(|_| c == 0);
                row = row.child(match mark {
                    Some(mark) => {
                        let words = self.shown(c, words, true);
                        self.frame(id, role, c).child(beside(&words, class, mark))
                    }
                    None => self.cell(id, words, role, class, c),
                });
            }
            body = body.child(self.record(r, row));
        }
        root.child(body)
    }

    fn cell(&self, id: String, words: &str, role: &str, text_class: &str, c: usize) -> Div {
        self.frame(id, role, c)
            .child(text(self.shown(c, words, false)).class(text_class))
    }

    /// The empty cell `c`.
    fn frame(&self, id: String, role: &str, c: usize) -> Div {
        let mut cell = div()
            .id(id)
            .class("fs-table-cell")
            .attr("role", role)
            .w(self.fitted.as_ref().map_or(self.width, |f| f.width(c)));
        if self.of.is_some() {
            cell = cell.attr("aria-colindex", (c + 1).to_string());
        }
        cell
    }
}

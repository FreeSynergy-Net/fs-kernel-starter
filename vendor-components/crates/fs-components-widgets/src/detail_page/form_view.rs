//! The page as a [`FormView`] of the form `single-record@^1.2.0`: the first record is the page; `label` names it, `preview` is its
//! picture (a module that maps no `preview` has records without a face), `summary` and `state` stand under the name, `mark` is the kind of actor below them, `fields` are the cards. The values of a field are found by their PATH, never
//! by position, so a field with two values (two e-mails) shows two cards under one label and a field without a value shifts nothing.
//! An older Minor (1.0.0, 1.1.0, whose `fields` do not repeat) is read the same way (tolerant reader, `forms.txt` rule "repeated value").
//!
//! The same adapter ([`heads`], [`section`]) reads the channel `columns` of the form `rows` for the people workbench: one rule for
//! every reader of a record.
//!
//! Pattern: Abstract Factory (`View`) + Adapter (`FormInput` in, [`Sheet`] out).

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::actor_mark::Mark;
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::referent::ShownText;

use fs_components_core::keys::Key;

use super::{Field, FieldKind, Section, Sheet, page};
use crate::person_face::PersonFace;
use crate::row_commands::{FireRow, Outcome, RowCommands};

/// The widget this view is (`widget` of the block `detail-page`).
pub const WIDGET: &str = "DetailPage";

/// The channel of `single-record` that carries the fields.
pub const FIELDS: &str = "fields";

/// What names one field of a channel: its path, the words shown for it and what it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Head {
    /// The path of the field (what its values carry).
    pub path: String,
    /// The words shown as its label.
    pub shown: String,
    /// What it holds, from the block of its type.
    pub kind: FieldKind,
}

impl Head {
    /// A head: the path of the field, the words shown for it and what it holds.
    #[must_use]
    pub fn new(path: impl Into<String>, shown: impl Into<String>, kind: FieldKind) -> Self {
        Self {
            path: path.into(),
            shown: shown.into(),
            kind,
        }
    }
}

/// The heads of the fields behind `channel`, in the order of the module's map (none when the module does not fill it).
pub fn heads(input: &FormInput, channel: &str, say: &dyn Fn(&str) -> String) -> Vec<Head> {
    input.channel(channel).map_or_else(Vec::new, |c| {
        c.fields
            .iter()
            .map(|f| Head {
                path: f.name.clone(),
                shown: f.shown(say),
                kind: FieldKind::of_block(&f.block),
            })
            .collect()
    })
}

/// [`section_said`] for a caller without sentences.
pub fn section(row: &FormRow, channel: &str, heads: &[Head]) -> Section {
    section_said(row, channel, heads, &str::to_owned)
}

/// The one section (no title) of a record: every head with what its values from `channel` show, in the order of the module; a head
/// without a value gives no field. A reference is plain text, whatever the type of the head. Until the type catalog gives groups
/// there is exactly one section.
pub fn section_said(
    row: &FormRow,
    channel: &str,
    heads: &[Head],
    say: &dyn Fn(&str) -> String,
) -> Section {
    let fields = heads
        .iter()
        .filter_map(|h| {
            let held: Vec<_> = row
                .field_values(channel, &h.path)
                .filter(|v| !v.key().trim().is_empty())
                .collect();
            let kind = if held.iter().all(|v| v.plain().is_some()) {
                h.kind
            } else {
                FieldKind::Text
            };
            let values: Vec<String> = held.iter().map(|v| v.shown(say).into_string()).collect();
            (!values.is_empty()).then(|| Field::many(&h.shown, values).kind(kind))
        })
        .collect();
    Section::new("", fields)
}

/// The sheet of one record of a `single-record` form.
pub fn sheet(input: &FormInput, row: &FormRow, ctx: &DrawCtx) -> Sheet {
    let text = |channel: &str| {
        let shown = row.first_shown(channel, &*ctx.say);
        shown.map_or_else(String::new, ShownText::into_string)
    };
    let heads = heads(input, FIELDS, &*ctx.say);
    let mut sheet = Sheet::new(
        row.label_in("label", &*ctx.say),
        vec![section_said(row, FIELDS, &heads, &*ctx.say)],
    )
    .with_summary(text("summary"))
    .with_state(text("state"))
    .with_mark(Mark::of(row, ctx));
    if !PersonFace::belongs_to(input) {
        sheet = sheet.without_face();
    } else if let Some(image) = row.plain("preview") {
        sheet = sheet.with_image(image);
    }
    sheet
}

unit_view! {
    /// The view of the block `detail-page`.
    View => WIDGET
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        Box::new(MountedPage {
            held: Mutex::new(input),
            ctx,
        })
    }
}

struct MountedPage {
    held: Mutex<FormInput>,
    ctx: DrawCtx,
}

impl MountedPage {
    /// The two words of the record `key`, fired through the write port of the window.
    fn commands(&self, key: &str) -> RowCommands {
        RowCommands::new("detail-page", key, Arc::new(FireRow::in_window(&self.ctx)))
    }
}

impl BlincMounted for MountedPage {
    fn build(&self, width: f32, _height: f32) -> Div {
        let input = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let out = div().class("fs-detail-frame").w(width).flex_col();
        // the first record is the page; a form of several records shows the first
        match input.rows.first() {
            Some(row) => {
                let commands = self.commands(&row.key);
                let body = page(
                    &sheet(&input, row, &self.ctx),
                    "detail-page",
                    "",
                    &|_, _| Vec::new(),
                );
                // the slot `menu`: a right click on the page opens the lines the host offers for the record
                out.child(body.id("detail-page").on_right_click(move |ctx| {
                    let _ = commands.menu_at((ctx.mouse_x, ctx.mouse_y));
                }))
            }
            None => out,
        }
    }
}

impl Mounted for MountedPage {
    fn key(&self, key: Key) -> bool {
        // the Menu key opens the menu of the record at the page
        let first = self
            .held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .rows
            .first()
            .map(|r| r.key.clone());
        match (key, first) {
            (Key::Other(93), Some(row)) => {
                let commands = self.commands(&row);
                !matches!(commands.menu_at(commands.anchor()), Outcome::Nothing)
            }
            _ => false,
        }
    }

    fn refresh(&self, input: FormInput) {
        *self.held.lock().unwrap_or_else(PoisonError::into_inner) = input;
    }
}

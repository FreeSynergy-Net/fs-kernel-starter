//! The frame at the side of a card from the rows of the form `cards-in-columns`: the path is the name of the column
//! (`column-label`), the title the `title`, the properties the channels the card has: `facts` (one line per field of the module),
//! `priority`, `state`, `assignee`, `description`. A channel that no module field fills and the row does not carry takes no place;
//! a channel the module fills but the row leaves empty is a line with an empty value (the frame draws it as the grey "set").
//! The names are the host's sentences for `channel.<name>` (a field of `facts`: `fact.<name>`, as on the card), else the bare name.
//!
//! Pattern: Strategy (`DetailContent`, the program's content of the frame) as an Object Adapter: it holds the source of the rows
//! and translates one row into the frame of the core. The core (`DetailFrame`) knows nothing of channels. The main button is none:
//! the moves are the buttons the frame brings itself.
//!
//! An empty line is filled (button "set") by the host's own command: the first open line of the card's context menu whose question
//! (`ask_of`) has an open field of the line's channel or module field; pressing runs it the way a chosen menu line runs (question,
//! gesture). No such line: no fill, the board draws "set" disabled. Two fields under one shown name: no fill (never guess).

use std::sync::Arc;

use fs_components_core::ask::AskItem;
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::Gesture;
use fs_components_core::row_commands::FireRow;
use fs_components_fields::Say;

use super::read::fact_label;
use super::source::FormSource;
use crate::detail::{DetailContent, DetailFrame, Fill};

/// The channels shown as plain properties, in order (after `facts`).
const OWN: [&str; 4] = ["priority", "state", "assignee", "description"];

/// The content of the frame of a card, read from the rows of the form.
pub struct FormDetail {
    source: Arc<FormSource>,
    say: Arc<dyn Say>,
    run: Option<Arc<FireRow>>,
}

impl FormDetail {
    /// The content over `source` (the rows as they are now); `say` words the names.
    pub fn new(source: Arc<FormSource>, say: Arc<dyn Say>) -> Self {
        Self {
            source,
            say,
            run: None,
        }
    }

    /// The empty lines can be filled: `run` takes the chosen command through the write port and the window's overlays.
    #[must_use]
    pub fn filled_by(mut self, run: FireRow) -> Self {
        self.run = Some(Arc::new(run));
        self
    }
}

impl DetailContent for FormDetail {
    fn frame(&self, card: &str) -> Option<DetailFrame> {
        self.source
            .read(|input| frame_of(input, self.say.as_ref(), card))
    }

    fn fill(&self, card: &str, name: &str) -> Option<Fill> {
        let run = self.run.clone()?;
        let wanted = self.source.read(|input| {
            let row = input.rows.iter().find(|r| r.key == card)?;
            let mut named = lines_of(input, row, self.say.as_ref())
                .into_iter()
                .filter(|l| l.name == name);
            let first = named.next()?;
            named
                .all(|l| l.fields == first.fields)
                .then_some(first.fields)
        })?;
        let write = self.source.write();
        let entry = write.menu_lines(Some(card)).into_iter().find(|line| {
            line.locked.is_none()
                && write
                    .ask_of(Gesture::menu_entry(&line.entry), Some(card))
                    .ok()
                    .flatten()
                    .is_some_and(|ask| asks_for(&ask.items, &wanted))
        })?;
        let card = card.to_owned();
        Some(Arc::new(move |origin: &str| {
            run.run_entry(&card, origin, &entry.entry);
        }))
    }
}

/// One line of the frame: the shown name, the value and the names under which a command may ask for it (channel and module fields).
struct Line {
    name: String,
    value: String,
    fields: Vec<String>,
}

/// Is there an open, visible field of one of the names `wanted` in the question (groups opened)?
fn asks_for(items: &[AskItem], wanted: &[String]) -> bool {
    items.iter().any(|item| match item {
        AskItem::Group(group) => asks_for(&group.items, wanted),
        AskItem::Field(f) => !f.hidden && f.locked.is_none() && wanted.contains(&f.name),
    })
}

/// The sentence of `key`, or `name` when the host has none (`say` answers the key itself then).
fn named(say: &dyn Say, key: &str, name: &str) -> String {
    said_or(say.say(key), key, name)
}

/// What a channel of a row shows as one text (the channel may repeat): non-empty values joined by a comma.
fn joined(row: &FormRow, channel: &str, say: &dyn Say) -> String {
    row.shown(channel, &|k| say.say(k))
        .iter()
        .map(|v| v.as_str().trim())
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The lines of the channel `facts`: for each field the values that carry ITS path (one line per value under the same name; none = one
/// line with an empty value), never by position. A field the module maps also to `assignee` is the assignee line.
fn fact_lines(input: &FormInput, row: &FormRow, say: &dyn Say) -> Vec<Line> {
    let fields = input.channel("facts").map_or(&[][..], |c| &c.fields[..]);
    let in_assignee: Vec<&str> = input.channel("assignee").map_or_else(Vec::new, |c| {
        c.fields.iter().map(|f| f.name.as_str()).collect()
    });
    fields
        .iter()
        .filter(|f| !in_assignee.contains(&f.name.as_str()))
        .flat_map(|f| {
            let name = named(say, &fact_label(f), &f.name);
            let values = row.field_shown("facts", &f.name, &|k| say.say(k));
            let lines: Vec<String> = if values.is_empty() {
                vec![String::new()]
            } else {
                values
                    .iter()
                    .map(|v| v.as_str().trim().to_owned())
                    .collect()
            };
            lines.into_iter().map(move |value| Line {
                name: name.clone(),
                value,
                fields: vec![f.name.clone()],
            })
        })
        .collect()
}

/// The frame of the card `card`, or `None` when no row has this key.
fn frame_of(input: &FormInput, say: &dyn Say, card: &str) -> Option<DetailFrame> {
    let row = input.rows.iter().find(|r| r.key == card)?;
    let words = |k: &str| say.say(k);
    let shown = |channel: &str| row.first_shown(channel, &words);
    let path = shown("column-label").or_else(|| shown("column"));
    let mut frame = DetailFrame::new(row.label_in("title", &words))
        .path(path.as_ref().map_or("", |p| p.as_str()));
    for line in lines_of(input, row, say) {
        frame = frame.property(line.name, line.value);
    }
    Some(frame)
}

/// The property lines of a row, in the order of the frame.
fn lines_of(input: &FormInput, row: &FormRow, say: &dyn Say) -> Vec<Line> {
    let mut lines = fact_lines(input, row, say);
    let mapped = |name: &str| {
        input
            .channel("facts")
            .is_some_and(|c| c.fields.iter().any(|f| f.name == name))
    };
    for channel in OWN {
        let value = joined(row, channel, say);
        // a field of `facts` with the same name wins (no double); no module field and no value: no line
        if mapped(channel) || (value.is_empty() && input.channel(channel).is_none()) {
            continue;
        }
        let name = named(say, &format!("channel.{channel}"), channel);
        let mut fields = vec![channel.to_owned()];
        if let Some(c) = input.channel(channel) {
            fields.extend(c.fields.iter().map(|f| f.name.clone()));
        }
        lines.push(Line {
            name,
            value,
            fields,
        });
    }
    lines
}

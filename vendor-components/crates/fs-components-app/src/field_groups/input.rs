//! One input of one value of a field: the component of `fs-components-fields` for the kind, the colour chips, the block `when-input` for the kinds of time, a plain line where the registry has
//! none (text), the choice, or the person picker.
//!
//! Pattern: Adapter (one `ValueInput` over the several input types) + Strategy by `AskKind` (the mapping to `fields::Kind` stands
//! here ONCE, as the neutral `AskKind` promised). The input keeps its text itself, outside anything that is drawn again, so a redraw
//! of the dialog never takes the keyboard from the line being typed in.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_fields::controls::{Segmented, swatch_grid};
use fs_components_fields::{ChoiceInput, FieldInput, Kind, Look, Say, Steps};
use fs_components_form::ask::{AskField, AskKind};
use fs_components_form::choice_source::ChoiceSource;
use fs_components_form::form_write::WriteValue;
use fs_components_primitives::{FieldSize, SearchField};
use fs_components_when::WhenFace;
use fs_components_widgets::disabled::Labels;
use fs_components_widgets::live::Live;
use fs_components_widgets::person_picker::CandidateSource;
use fs_components_words::DateNames;

use super::input_parts::{choice, palette_of, quiet};
use super::person::PersonInput;
use super::sourced::Changed;
use super::timed;
use super::words::Words;

/// What every input of one dialog shares.
#[derive(Clone)]
pub(crate) struct Ctx {
    pub look: Look,
    pub say: Arc<dyn Say>,
    pub words: Words,
    /// The names of weekdays and months of the date inputs.
    pub dates: Arc<dyn DateNames>,
    /// The words of a field that cannot be changed yet (the tooltip over its value).
    pub labels: Labels,
    pub people: Option<Arc<dyn CandidateSource>>,
    /// Where the options of a field with a source come from.
    pub choices: Arc<dyn ChoiceSource>,
    /// Told when the reader changed a value (the options that depend on it are asked again).
    pub changed: Changed,
    /// The dialog's area; an input that changes what is drawn (the person choice) draws it again.
    pub live: Live,
}

/// What an input calls after each change of its text.
pub(super) type Hook = Arc<dyn Fn(&str) + Send + Sync>;

/// How the text of the input becomes the value of the argument.
#[derive(Clone, Copy)]
enum Parse {
    Text,
    Time,
    Number,
    Whole,
    Flag,
}

#[derive(Clone)]
enum Body {
    Field(FieldInput),
    Choice(ChoiceInput),
    Swatch(Segmented),
    Plain(SearchField),
    Person(Box<PersonInput>),
    /// A kind of time: the block `when-input`.
    When(Arc<dyn WhenFace>),
}

/// The input of one value.
#[derive(Clone)]
pub(super) struct ValueInput {
    body: Body,
    parse: Parse,
    /// The least and the greatest value (a number, a whole number) or length (text), and the step of a number, from the field.
    bounds: Steps,
    id: String,
}

/// The length of `text` in characters, as a number (the bounds of a text are lengths).
#[allow(clippy::cast_precision_loss)] // a text is far shorter than 2^52 characters
fn count(text: &str) -> f64 {
    text.chars().count() as f64
}

/// The declared range of a field (bounds and step).
pub(super) fn steps_of(field: &AskField) -> Steps {
    Steps::new(field.min, field.max, field.step)
}

/// The text of a value as an input takes it.
pub(super) fn text_of(value: &WriteValue) -> String {
    match value {
        WriteValue::Text(t) | WriteValue::Time(t) => t.clone(),
        WriteValue::Flag(f) => f.to_string(),
        WriteValue::Number(n) if n.fract() == 0.0 && n.abs() < 1e15 => format!("{n:.0}"),
        WriteValue::Number(n) => n.to_string(),
        // `Clear` (and any value a later version adds) shows as an empty input
        _ => String::new(),
    }
}

impl ValueInput {
    /// An input for `kind` with the id prefix `id`, starting with `initial`.
    pub fn new(
        kind: &AskKind,
        bounds: Steps,
        label: &str,
        id: &str,
        initial: Option<&WriteValue>,
        ctx: &Ctx,
    ) -> Self {
        let text = initial.map(text_of).unwrap_or_default();
        let hook: Hook = {
            let (changed, ctx) = (ctx.changed.clone(), ctx.clone());
            Arc::new(move |_: &str| changed.notify(&ctx))
        };
        let said = || quiet(&ctx.say, label, &ctx.words);
        let wired = |input: FieldInput, parse: Parse| {
            let input = input.value(&text).name(id).on_change({
                let hook = Arc::clone(&hook);
                move |t| hook(t)
            });
            (Body::Field(input), parse)
        };
        // a number with a fraction: the hook gets the canonical text (the value read from `1,5` is 1.5); a text the number edge
        // refuses is handed on as typed, and the problem of the field is shown (it never becomes a value)
        let number = |input: FieldInput| {
            let format = ctx.words.fields.number_format();
            let input = input
                .number_format(format)
                .value(&text)
                .name(id)
                .on_change({
                    let hook = Arc::clone(&hook);
                    move |t| hook(&format.canonical(t).unwrap_or_else(|_| t.to_owned()))
                });
            (Body::Field(input), Parse::Number)
        };
        let field =
            |kind: Kind, parse: Parse| wired(FieldInput::new(kind, ctx.look, said()), parse);
        let plain = |parse: Parse| {
            let line = SearchField::new("").size(FieldSize::Body);
            line.set_text(&text);
            (Body::Plain(line.on_change(Arc::clone(&hook))), parse)
        };
        let timed_face = timed::value_kind(kind)
            .and_then(|k| timed::input(&k, |s| s.value(&text), label, id, ctx, Arc::clone(&hook)));
        let (body, parse) = match kind {
            _ if timed_face.is_some() => (
                timed_face.map_or_else(|| plain(Parse::Time).0, Body::When),
                Parse::Time,
            ),
            AskKind::Text => plain(Parse::Text),
            AskKind::Number => number(FieldInput::number(ctx.look, said()).steps(bounds)),
            AskKind::Multiline => field(Kind::Multiline, Parse::Text),
            AskKind::Integer => wired(
                FieldInput::new(Kind::Integer, ctx.look, said()).steps(bounds),
                Parse::Whole,
            ),
            AskKind::Flag => field(Kind::Flag, Parse::Flag),
            AskKind::Duration => field(Kind::Duration, Parse::Text),
            AskKind::Email => field(Kind::Email, Parse::Text),
            AskKind::Phone => field(Kind::Phone, Parse::Text),
            AskKind::Address => field(Kind::Address, Parse::Text),
            AskKind::Link => field(Kind::Link, Parse::Text),
            AskKind::Keywords => field(Kind::Keywords, Parse::Text),
            AskKind::Color { palette } => (
                Body::Swatch(swatch_grid(&palette_of(palette, &ctx.words), &text).id(id)),
                Parse::Text,
            ),
            AskKind::Choice { options } => (
                Body::Choice(choice(options, label, id, &text, ctx, hook)),
                Parse::Text,
            ),
            AskKind::Person => match &ctx.people {
                Some(source) => (
                    Body::Person(Box::new(PersonInput::new(
                        Arc::clone(source),
                        id,
                        &text,
                        ctx,
                    ))),
                    Parse::Text,
                ),
                None => field(Kind::Reference, Parse::Text),
            },
            _ => field(Kind::Reference, Parse::Text),
        };
        Self {
            body,
            parse,
            bounds,
            id: id.to_owned(),
        }
    }

    /// A date or date-time input (`kind`) that starts with `parts` as they were typed.
    pub fn timed(kind: &AskKind, parts: Vec<String>, label: &str, id: &str, ctx: &Ctx) -> Self {
        let (changed, own) = (ctx.changed.clone(), ctx.clone());
        let hook: Hook = Arc::new(move |_: &str| changed.notify(&own));
        let face = timed::value_kind(kind)
            .and_then(|k| timed::input(&k, |s| s.typed(parts), label, id, ctx, hook));
        Self {
            body: face.map_or_else(|| Body::Plain(SearchField::new("")), Body::When),
            parse: Parse::Time,
            bounds: Steps::default(),
            id: id.to_owned(),
        }
    }

    /// The text typed or chosen now (the stored form of the kind).
    pub fn text(&self) -> String {
        match &self.body {
            Body::Field(f) => f.text(),
            Body::Choice(c) => c.text(),
            Body::Swatch(s) => s.chosen().unwrap_or_default(),
            Body::Plain(p) => p.text(),
            Body::Person(p) => p.text(),
            Body::When(w) => w.text(),
        }
    }

    /// The parts as typed now; a plain line, a choice, a swatch or a person has one.
    pub fn parts(&self) -> Vec<String> {
        match &self.body {
            Body::Field(f) => f.parts(),
            Body::When(w) => w.parts(),
            _ => vec![self.text()],
        }
    }

    /// Nothing is given. A flag is always answered (off is an answer).
    pub fn is_blank(&self) -> bool {
        !matches!(self.parse, Parse::Flag) && self.text().trim().is_empty()
    }

    /// What is wrong with the text now, as a sentence of the reader's words.
    pub fn problem(&self, ctx: &Ctx) -> Option<String> {
        let say = |p: fs_components_fields::Problem| ctx.words.fields.said(&*ctx.say, p.key());
        let bound = |n: f64| {
            self.bounds
                .excludes(n)
                .then(|| say(fs_components_fields::Problem::OutOfRange))
        };
        match (&self.body, self.parse) {
            // a number and a text have their bounds too: the value, or the length of the text
            (Body::Field(f), Parse::Whole | Parse::Number) => f
                .problem()
                .map(say)
                .or_else(|| self.text().trim().parse::<f64>().ok().and_then(bound)),
            (Body::Field(f), Parse::Text) => f.problem().map(say).or_else(|| {
                (!self.is_blank())
                    .then(|| bound(count(self.text().trim())))
                    .flatten()
            }),
            (Body::Field(f), _) => f.problem().map(say),
            (Body::Choice(c), _) => c.problem().map(say),
            (Body::When(w), _) => w.problem().map(say),
            (Body::Plain(_), Parse::Text) if !self.is_blank() => bound(count(self.text().trim())),
            _ => None,
        }
    }

    /// The value for the argument; `None` when blank or not readable.
    pub fn value(&self) -> Option<WriteValue> {
        if self.is_blank() {
            return None;
        }
        let text = self.text();
        let text = text.trim();
        Some(match self.parse {
            Parse::Text => WriteValue::Text(text.to_owned()),
            Parse::Time => WriteValue::Time(text.to_owned()),
            Parse::Flag => WriteValue::Flag(text == "true"),
            Parse::Number | Parse::Whole => WriteValue::Number(text.parse().ok()?),
        })
    }

    /// The element; the id of the part is `id` (a plain line: the wrapper).
    pub fn build(&self) -> Div {
        match &self.body {
            Body::Field(f) => div().w_full().child(f.build()),
            Body::Choice(c) => div().w_full().child(c.build()),
            Body::Swatch(s) => div().w_full().child(s.build()),
            Body::Plain(p) => div().id(&self.id).w_full().child(p.build()),
            Body::Person(p) => div().w_full().child(p.build()),
            Body::When(w) => div().w_full().child(w.build()),
        }
    }
}

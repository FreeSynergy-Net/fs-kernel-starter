//! The inner part of a select: what is drawn for each mode. The ONLY file of the block that uses Blinc for the control.
//!
//! Pattern: Strategy — [`Inner`] draws the control from the pure state; [`Plain`] is what Blinc has (a dropdown for one
//! choice, `cn::combobox_multi` (built with a key of its own) for several, a text field with Blinc's inline suggestion for a typed name). Another control
//! replaces it here, nowhere else.
//!
//! Limits of Blinc's controls: the list of several choices has no row of its own for "New ..." (the offer stays a button under
//! it) and says "No results found" in English only; the inline suggestion matches with case.

use std::sync::{Arc, PoisonError};

use blinc_cn::components::combobox::ComboboxBuilder;
use blinc_core::BlincContextState;
use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;
use blinc_layout::selector::InputRef;
use blinc_layout::widgets::text_input::{SharedTextInputData, text_input};
use fs_components_core::actor_mark::beside;
use fs_components_primitives::FieldData;

use super::labels::Labels;
use super::model::{Mode, State, Wait};
use super::option_lines::{listed, option};
use super::slot::Slot;
use super::step::Step;
use crate::disabled::{Disabled, Labels as DisabledLabels, Why};
use crate::dropdown::dropdown;

type Call = Arc<dyn Fn(&str) + Send + Sync>;

/// The width of the open list of one choice (an overlay, placed by a number), and what Blinc's list of several choices is
/// given when the place did not say. How wide the control itself grows is not here: the style sheet says it.
const LIST_WIDTH: f32 = 260.0;

/// What the person's hands do: the control reports, the view decides.
#[derive(Clone)]
pub struct Act {
    /// A record was chosen (one choice).
    pub pick: Call,
    /// A record was ticked or unticked (`multiple`).
    pub tick: Call,
    /// Text was typed into the field of `suggest`.
    pub typed: Call,
    /// The offer to create was pressed; `None` when nothing can be created here.
    pub create: Option<Arc<dyn Fn() + Send + Sync>>,
}

/// Draws the control of a select.
pub trait Inner: Send + Sync {
    /// The control for this state. `room` is what the place gives in pixels (`None`: it did not say); the widest the control
    /// grows is the style's. `id` is the prefix of the ids.
    fn draw(&self, room: Option<f32>, id: &str, state: &State, labels: &Labels, act: &Act) -> Div;
}

/// The controls Blinc has.
pub struct Plain {
    data: SharedTextInputData,
    line: InputRef,
    _keep: FieldData,
    slot: Slot,
}

impl Plain {
    /// A plain inner part; the text field keeps its data for the life of the select.
    pub fn new() -> Self {
        let keep = FieldData::new();
        Self {
            data: keep.text_input(),
            line: InputRef::new(),
            _keep: keep,
            slot: Slot::default(),
        }
    }
}

impl Default for Plain {
    fn default() -> Self {
        Self::new()
    }
}

/// The element as wide as its place; without a word from the place the style sheet alone says the width.
fn within(element: Div, room: Option<f32>) -> Div {
    match room {
        Some(room) => element.w(room),
        None => element,
    }
}

fn button(id: String, label: &str, class: &'static str, press: Arc<dyn Fn() + Send + Sync>) -> Div {
    div()
        .id(id)
        .class(class)
        .attr("role", "button")
        .attr("tabindex", "0")
        .on_click(move |_| press())
        .child(text(label.to_owned()).class("fs-select-label"))
}

impl Plain {
    /// The source is read or failed and there is no option: nothing to create, the reason (or the word "loading") instead.
    fn waiting(room: Option<f32>, id: &str, state: &State, labels: &Labels) -> Div {
        let (words, busy) = match state.wait() {
            Wait::Failed(why) if why.is_empty() => (labels.failed.clone(), false),
            Wait::Failed(why) => (why.clone(), false),
            Wait::Loading | Wait::Ready => (labels.loading.clone(), true),
        };
        let trigger = within(div(), room)
            .id(format!("{id}-trigger"))
            .class("fs-select-trigger")
            .attr("role", "combobox")
            .attr("data-wait", if busy { "busy" } else { "failed" })
            .child(text(words.clone()).class("fs-select-none"));
        Disabled::new(
            &format!("{id}-trigger"),
            Why::Now(words),
            &DisabledLabels::default(),
        )
        .wrap(if busy {
            trigger.attr("aria-busy", "true")
        } else {
            trigger
        })
    }

    fn single(room: Option<f32>, id: &str, state: &State, labels: &Labels, act: &Act) -> Div {
        let shown = state
            .chosen_one()
            .and_then(|iri| state.label_of(&iri).map(str::to_owned));
        let mark = state
            .chosen_one()
            .and_then(|iri| state.mark_of(&iri).cloned());
        let value = shown.clone().unwrap_or_else(|| labels.none.clone());
        let class = if shown.is_some() {
            "fs-select-value"
        } else {
            "fs-select-none"
        };
        let trigger = move |_open: bool| {
            let name = match &mark {
                Some(mark) => beside(&value, class, mark),
                None => div().child(text(value.clone()).class(class)),
            };
            within(div(), room)
                .class("fs-select-trigger")
                .attr("role", "combobox")
                .attr("aria-haspopup", "listbox")
                .child(name)
                .child(text("\u{25BE}").class("fs-select-icon"))
        };
        // the arrows of the closed control walk the options; they are bound on the trigger (the one tab stop), not on a wrapper
        let mut menu = listed(
            dropdown(trigger)
                .width(LIST_WIDTH)
                .keys(arrows(state.clone(), Arc::clone(&act.pick))),
            state,
            act,
        );
        if let Some(create) = &act.create {
            let create = Arc::clone(create);
            menu = menu.item(labels.create.clone(), move || create());
        }
        div().id(format!("{id}-control")).child(menu.into_element())
    }

    fn several(
        &self,
        room: Option<f32>,
        id: &str,
        state: &State,
        labels: &Labels,
        act: &Act,
    ) -> Div {
        let key = self.slot.key();
        let values = BlincContextState::get().use_signal_keyed(&format!("{key}_values"), Vec::new);
        let chosen = state.chosen();
        if values.try_get().as_ref() != Some(&chosen) {
            values.set(chosen);
        }
        let options = state.entries().iter().map(|e| option(id, state, e));
        let tick = Arc::clone(&act.tick);
        let combobox = ComboboxBuilder::with_key_multi(key, values)
            .options(options)
            .placeholder(labels.suggest.clone()) // Blinc shows it in the search field too
            .w(room.unwrap_or(LIST_WIDTH))
            .on_change(move |iri| tick(iri));
        let mut list = div().id(format!("{id}-control")).flex_col();
        list = list.child(combobox);
        if let Some(create) = &act.create {
            list = list.child(button(
                format!("{id}-create"),
                &labels.create,
                "fs-select-option",
                Arc::clone(create),
            ));
        }
        list
    }

    fn field(&self, room: Option<f32>, id: &str, state: &State, labels: &Labels, act: &Act) -> Div {
        {
            let mut data = self.data.lock().unwrap_or_else(PoisonError::into_inner);
            if data.value != state.typed() {
                state.typed().clone_into(&mut data.value);
                data.cursor = data.value.chars().count();
            }
        }
        let names: Vec<String> = state.entries().iter().map(|e| e.label.clone()).collect();
        let proposed = proposal(&names, state.typed());
        let (typed, data) = (Arc::clone(&act.typed), Arc::clone(&self.data));
        let line = fs_components_primitives::with_field_font(text_input(&self.data))
            .bind(&self.line)
            .id(&format!("{id}-field"))
            .placeholder(&labels.suggest)
            .suggestion(proposed)
            .w_full()
            .on_change(move |now: &str| {
                // Blinc calls this with the data unlocked and draws the field after it
                data.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .suggestion = proposal(&names, now);
                typed(now);
            });
        within(div(), room).class("fs-select-field").child(line)
    }
}

/// What Up and Down do on the trigger of a closed select: choose the option before or after the chosen one (`pick`); every other key
/// is not used.
fn arrows(state: State, pick: Call) -> crate::dropdown::KeyHook {
    Arc::new(move |event| {
        Step::of(&event)
            .and_then(|step| step.from(&state))
            .is_some_and(|iri| {
                pick(&iri);
                true
            })
    })
}

/// The name Blinc is to propose for what is typed: the first one that goes on from it (empty: none).
fn proposal(names: &[String], typed: &str) -> String {
    names
        .iter()
        .find(|n| n.len() > typed.len() && n.starts_with(typed))
        .cloned()
        .unwrap_or_default()
}

impl Inner for Plain {
    fn draw(&self, room: Option<f32>, id: &str, state: &State, labels: &Labels, act: &Act) -> Div {
        match state.mode() {
            Mode::Waiting => Self::waiting(room, id, state, labels),
            Mode::Empty => match &act.create {
                Some(create) => within(
                    button(
                        format!("{id}-trigger"),
                        &labels.empty,
                        "fs-select-trigger",
                        Arc::clone(create),
                    ),
                    room,
                ),
                None => Disabled::new(
                    &format!("{id}-trigger"),
                    Why::Now(labels.empty_locked.clone()),
                    &DisabledLabels::default(),
                )
                .wrap(
                    within(div(), room)
                        .id(format!("{id}-trigger"))
                        .class("fs-select-trigger")
                        .attr("role", "combobox")
                        .child(text(labels.none.clone()).class("fs-select-none")),
                ),
            },
            Mode::Single => Self::single(room, id, state, labels, act),
            Mode::Multiple => self.several(room, id, state, labels, act),
            Mode::Suggest => self.field(room, id, state, labels, act),
        }
    }
}

#[cfg(test)]
#[path = "inner_tests.rs"]
mod tests;

//! The options of a select as the lines of its two lists, an actor with its mark.
//!
//! Pattern: Adapter — an [`Entry`] in, a line of our dropdown or of Blinc's combobox out.

use std::sync::Arc;

use blinc_cn::components::combobox::ComboboxOption;
use blinc_layout::div::div;
use blinc_layout::prelude::text;
use fs_components_core::actor_mark::element;

use super::inner::Act;
use super::model::{Entry, State};
use crate::dropdown::Dropdown;

/// `menu` with one line per option, the chosen one ticked, an actor with its mark.
pub(super) fn listed(mut menu: Dropdown, state: &State, act: &Act) -> Dropdown {
    for e in state.entries() {
        let (pick, iri) = (Arc::clone(&act.pick), e.iri.clone());
        let label = if state.is_chosen(&e.iri) {
            format!("\u{2713} {}", e.label)
        } else {
            e.label.clone()
        };
        let choose = move || pick(&iri);
        menu = match &e.mark {
            Some(mark) => menu.item_marked(label, mark.clone(), choose),
            None => menu.item(label, choose),
        };
    }
    menu
}

/// One row of the list of several choices: Blinc's row, our id, role and name inside it.
pub(super) fn option(id: &str, state: &State, entry: &Entry) -> ComboboxOption {
    let on = if state.is_chosen(&entry.iri) {
        "true"
    } else {
        "false"
    };
    let (id, label) = (format!("{id}-option-{}", entry.iri), entry.label.clone());
    // Blinc shows the chosen name of its closed control as a text only, so the word goes with it there
    let mark = entry.mark.clone();
    let shown = mark
        .as_ref()
        .map_or_else(|| entry.label.clone(), |m| m.named(&entry.label));
    ComboboxOption::new(&entry.iri, &shown).content(move || {
        let row = div()
            .id(id.clone())
            .w_full()
            .attr("role", "checkbox")
            .attr("aria-checked", on)
            .flex_row()
            .items_center()
            .gap(1.0)
            .attr("aria-label", &label)
            .child(text(label.clone()).size(14.0).no_cursor());
        match &mark {
            Some(mark) => row.child(element(mark)),
            None => row,
        }
    })
}

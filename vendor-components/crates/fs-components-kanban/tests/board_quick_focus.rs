//! The quick entry takes the keyboard when it is opened: what is typed right after "+ Add card" is not lost.
//!
//! Tests: input tests over Blinc's tree and router; the frame step that hands out a deferred focus is run as the window runs it.
//! Mutants: `open_quick` does not ask for the keyboard (`typing_right_after_add_card_lands_in_the_entry`); only the click asks, the
//! key N does not (`the_key_n_opens_an_entry_that_has_the_keyboard`).
//! Pattern: none; tests of one element.

#![allow(clippy::pedantic)]

mod board_common;

use std::sync::Arc;

use blinc_layout::widgets::text_input::{blur_all_text_inputs, process_pending_input_focus};
use board_common::{Rig, sample};
use fs_components_kanban::{BoardBench, Labels, MemoryBoard};

fn rig(b: &MemoryBoard) -> Rig {
    let bench = BoardBench::new(Arc::new(b.clone()), Labels::default())
        .events(Arc::new(b.clone()))
        .id("B");
    let rig = Rig::new(bench, 1100.0, 640.0);
    blur_all_text_inputs();
    rig
}

/// What the window does after the click: build, hand out the focus; then the reader types and presses Enter.
fn type_and_enter(rig: &mut Rig, title: &str) {
    rig.rebuild();
    process_pending_input_focus();
    for ch in title.chars() {
        rig.tree
            .broadcast_text_input_event(ch, false, false, false, false);
    }
    rig.key(13, false);
}

#[test]
fn typing_right_after_add_card_lands_in_the_entry() {
    let b = sample();
    let mut rig = rig(&b);
    rig.click("B-add-todo");
    type_and_enter(&mut rig, "Pay");
    assert_eq!(b.log(), ["new:todo:Pay:false"]);
}

#[test]
fn the_key_n_opens_an_entry_that_has_the_keyboard() {
    let b = sample();
    let mut rig = rig(&b);
    assert!(rig.focus_board("B-grid"), "the grid is the tab stop");
    rig.key(13, false); // Enter: into the cell of the first card, where the cursor is
    rig.key(78, false);
    type_and_enter(&mut rig, "Pay");
    assert_eq!(b.log(), ["new:todo:Pay:false"]);
}

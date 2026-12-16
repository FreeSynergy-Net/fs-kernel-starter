//! Tests of `marked`: the mark stands beside the label of a marked record and nowhere else.
//!
//! Pattern: Specification (the rule of `marked` as a check).
//!
//! Mutants (each must turn a test red):
//! - the grid keeps text cells (no mark) or marks every column -> `only_the_label_cell_of_a_marked_record_is_drawn_by_the_mark`

use fs_components_core::actor_mark::Mark;
use fs_components_core::form_read::FormRow;

use crate::grid::{CellAt, CellView};
use crate::marked::Marked;
use crate::rows_form_tests::{ctx, input};

#[test]
fn only_the_label_cell_of_a_marked_record_is_drawn_by_the_mark() {
    blinc_theme::ThemeState::init(
        fs_components_render::host_theme_bundle(),
        blinc_theme::ColorScheme::Light,
    );
    let mut data = input();
    let plain = data.rows[0].key.clone();
    data.rows.push(FormRow::of(
        "bot",
        &[("label", "Helper"), ("mark", "core.ai")],
    ));
    let marked = Marked::of(&data, &ctx());
    assert_eq!(marked.mark("bot").map(Mark::word), Some("AI"));
    assert!(marked.mark(&plain).is_none());
    assert!(
        marked
            .cell(&CellAt::new("bot", "label", false, false))
            .is_some()
    );
    assert!(
        marked
            .cell(&CellAt::new("bot", "state", false, false))
            .is_none()
    );
    assert!(
        marked
            .cell(&CellAt::new(&plain, "label", false, false))
            .is_none()
    );
}

//! The inner part of the select as pictures: several choices (closed and, where the control has a list to open, open) and a
//! typed name (`suggest`) with the keyboard in the field. Pictures are kept when `FS_COMP_SHOTS` names a directory.
//!
//! Tests: pixel tests through the public interface of the select only, so the same file draws any inner part.

mod common;

use common::{Input, background, draw_tree, frame, ink, layout_with, serial};
use fs_components_widgets::select::{Entry, Labels, Props, STYLES, Select};

const W: u32 = 420;
const H: u32 = 360;

fn boards() -> Vec<Entry> {
    vec![
        Entry::new("urn:b:1", "Home"),
        Entry::new("urn:b:2", "Work"),
        Entry::new("urn:b:3", "Club"),
    ]
}

fn show(s: &Select) -> blinc_layout::prelude::RenderTree {
    // the sheet of Blinc's own widgets first, as a window has it
    let sheet = format!("{}{STYLES}", blinc_layout::ua_styles::UA_STYLES);
    layout_with(s.build(), 420.0, 360.0, &sheet)
}

fn keep(tree: &blinc_layout::prelude::RenderTree, name: &str) {
    let img = draw_tree(tree, W, H, name);
    assert!(
        ink(&img, (0, 0, W, H), background(&img)) > 600,
        "{name}: something is drawn"
    );
}

#[test]
fn several_choices() {
    let _g = serial();
    let s = Select::new(
        "boards",
        &Labels::default(),
        boards(),
        Props::default().multiple(true),
    )
    .id("x")
    .on_create(|| {});
    s.choose("urn:b:1");
    s.choose("urn:b:3");
    let mut tree = show(&s);
    keep(&tree, "multiple-closed.png");
    if let Some(node) = tree.query_by_id("x-control") {
        let b = tree.get_absolute_bounds(node).expect("bounds");
        Input::new().click_at(&mut tree, b.x + b.width.min(260.0) - 12.0, b.y + 16.0);
        frame(&mut tree, 420.0, 360.0);
        frame(&mut tree, 420.0, 360.0);
        keep(&tree, "multiple-open.png");
    }
}

#[test]
fn a_typed_name() {
    let _g = serial();
    let s = Select::new(
        "boards",
        &Labels::default(),
        boards(),
        Props::default().suggest(true),
    )
    .id("s");
    let mut tree = show(&s);
    Input::new().click(&mut tree, "s-field");
    for ch in ['W', 'o'] {
        tree.broadcast_text_input_event(ch, false, false, false, false);
        frame(&mut tree, 420.0, 360.0);
    }
    keep(&tree, "suggest-typed-Wo.png");
}

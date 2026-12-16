//! The carried card is opaque: what lies under it (a dark field, big text) does not shine through.
//!
//! Tests: a pixel test. Mutants (each makes it fail): `opacity` below 1 in `.fs-card-ghost`; the ghost without a layer of its own
//! (text under it is then drawn over its background); no background in `.fs-card-ghost`.
//!
//! Pattern: none; tests of one element.

mod common;

use blinc_core::Color;
use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;
use common::{draw_tree, layout_with, serial};
use fs_components_widgets::card::STYLES;
use fs_components_widgets::card::layer::ghost;

const W: u32 = 360;
const H: u32 = 160;

fn page(carried: bool) -> Div {
    let mut under = div()
        .absolute()
        .left(0.0)
        .top(0.0)
        .w(360.0)
        .h(160.0)
        .flex_col()
        .child(div().w(360.0).h(60.0).bg(Color::BLACK));
    for _ in 0..3 {
        under = under.child(text("WWWWWWWWWWWWWW").size(24.0).color(Color::BLACK));
    }
    let mut page = div().relative().w(360.0).h(160.0).child(under);
    if carried {
        let room = div().h(100.0);
        page = page.child(ghost("g", vec![room], (180.0, 80.0), (240.0, 120.0), None));
    }
    page
}

#[test]
fn nothing_under_the_carried_card_shines_through() {
    let _g = serial();
    let tree = layout_with(page(true), 360.0, 160.0, STYLES);
    let img = draw_tree(&tree, W, H, "ghost-over-text.png");
    let inside = *img.get_pixel(180, 80);
    // well inside the border and the rounded corners of the ghost (60..300 x 20..)
    for y in 32..110 {
        for x in 72..288 {
            assert_eq!(*img.get_pixel(x, y), inside, "shines through at {x},{y}");
        }
    }
}

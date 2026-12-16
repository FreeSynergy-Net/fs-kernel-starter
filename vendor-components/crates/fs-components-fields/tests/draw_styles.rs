//! Tests: the components of every type x 4 modes x light/dark, drawn offscreen, one test per style (one picture set per test
//! keeps each inside its time limit on a software GPU). Pattern: none (tests). They need a graphics adapter.
#![allow(clippy::pedantic)]

#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod common;

mod sample;

use std::sync::Arc;

use common::{background, draw, has_fonts, ink, serial};
use fs_components_fields::{FieldInput, KeysAsText, Kind, Look, Say, cell, compact, display};
use fs_components_styles::StyleId;
use sample::sample;

/// A page in the ground colour of the look: a frontend paints the ground, the components do not.
fn on_ground<I: blinc_layout::prelude::ElementBuilder + 'static>(
    look: &Look,
    w: f32,
    h: f32,
    ui: I,
) -> impl blinc_layout::prelude::ElementBuilder + use<I> {
    blinc_layout::div::div()
        .w(w)
        .h(h)
        .bg(Look::color(look.palette().ground))
        .child(ui)
}

fn draws_in(id: StyleId) {
    let _g = serial();
    for dark in [false, true] {
        let look = Look::new(id, dark);
        let tone = if dark { "dark" } else { "light" };
        for kind in Kind::ALL {
            let parts = sample(kind);
            let say: Arc<dyn Say> = Arc::new(KeysAsText);
            let file =
                |mode: &str| format!("{}-{tone}-{}-{mode}.png", id.name(), kind.field().key());
            let input = FieldInput::new(kind, look, say)
                .value(&kind.field().join(&parts))
                .build();
            let shots = [
                (
                    "input",
                    draw(
                        on_ground(&look, 640.0, 140.0, input),
                        640,
                        140,
                        &file("input"),
                    ),
                ),
                (
                    "display",
                    draw(
                        on_ground(
                            &look,
                            640.0,
                            200.0,
                            display(kind, &parts, &look, &KeysAsText),
                        ),
                        640,
                        200,
                        &file("display"),
                    ),
                ),
                (
                    "compact",
                    draw(
                        on_ground(&look, 640.0, 40.0, compact(kind, &parts, &look)),
                        640,
                        40,
                        &file("compact"),
                    ),
                ),
                (
                    "cell",
                    draw(
                        on_ground(&look, 640.0, 80.0, cell(kind, &parts, &look, false)),
                        640,
                        80,
                        &file("cell"),
                    ),
                ),
            ];
            assert!(
                has_fonts(),
                "no system fonts: the pictures would have no text (install DejaVu or Noto)"
            );
            for (mode, img) in shots {
                let n = ink(&img, (0, 0, img.width(), img.height()), background(&img));
                // a yes/no value in a line or a cell is a check mark of one icon: a few strokes
                let least = if kind == Kind::Flag && matches!(mode, "cell" | "compact") {
                    8
                } else {
                    20
                };
                assert!(
                    n > least,
                    "{} dark={dark} {} {mode}: no ink ({n})",
                    id.name(),
                    kind.field().key()
                );
            }
        }
    }
}

/// Makes the test of each style and, from the same lines, the list the guard reads: the two cannot differ.
macro_rules! style_tests {
    ($($test:ident => $style:ident,)+) => {
        const TESTED: &[StyleId] = &[$(StyleId::$style),+];

        $(
            #[test]
            fn $test() {
                draws_in(StyleId::$style);
            }
        )+
    };
}

style_tests! {
    every_component_draws_something_in_admin => Admin,
    every_component_draws_something_in_simple => Simple,
    every_component_draws_something_in_apple => Apple,
    every_component_draws_something_in_windows => Windows,
    every_component_draws_something_in_craft => Craft,
}

#[test]
fn no_style_is_without_its_own_drawing_test() {
    for id in StyleId::ALL {
        assert!(
            TESTED.contains(&id),
            "style {}: add its line to `style_tests!`",
            id.name()
        );
    }
}

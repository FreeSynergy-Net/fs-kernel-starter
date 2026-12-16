//! The tabs look as pictures: three names at the top and at the left, the child of the chosen one beside them; light and dark.
//! Pictures are kept when `FS_COMP_SHOTS` names a directory.
//!
//! Tests: pixel tests; something is drawn and the two edges differ.

mod common;

use std::sync::{Arc, Mutex};

use blinc_layout::div::div;
use blinc_layout::prelude::text;
use common::{background, draw, ink, serial, set_dark};
use fs_components_widgets::named_children::{Edge, Named, NamedChildren, looks, resolve};

const W: u32 = 560;
const H: u32 = 260;

#[derive(Debug)]
struct Boards(Mutex<Option<String>>);

impl NamedChildren for Boards {
    fn names(&self) -> Vec<Named> {
        vec![
            Named::new("urn:b:1", "Home"),
            Named::new("urn:b:2", "Work"),
            Named::new("urn:b:3", "Club"),
        ]
    }

    fn chosen(&self) -> Option<String> {
        self.0.lock().unwrap().clone()
    }

    fn choose(&self, key: Option<&str>) {
        *self.0.lock().unwrap() = key.map(str::to_owned);
    }
}

#[test]
#[allow(clippy::cast_precision_loss)]
fn three_names_at_the_top_and_at_the_left() {
    let _g = serial();
    for dark in [false, true] {
        set_dark(dark);
        let scheme = if dark { "dark" } else { "light" };
        let all: Vec<_> = ["top", "left"]
            .iter()
            .map(|word| {
                let set = Arc::new(Boards(Mutex::new(Some("urn:b:2".to_owned()))));
                let mounted = resolve(&looks(), None)
                    .look
                    .mount(set, Edge::named(word).unwrap());
                let frame = mounted.build(W as f32, H as f32, &|key, w, h| {
                    div()
                        .w(w)
                        .h(h)
                        .items_center()
                        .justify_center()
                        .child(text(format!("child of {key}")).class("fs-tab-label"))
                });
                let img = draw(frame, W, H, &format!("tabs-frame-{word}-{scheme}.png"));
                assert!(ink(&img, (0, 0, W, H), background(&img)) > 600, "{word}");
                img
            })
            .collect();
        assert_ne!(all[0], all[1]);
    }
    set_dark(false);
}

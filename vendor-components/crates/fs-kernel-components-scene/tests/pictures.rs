//! The block as a picture, drawn offscreen by Blinc from a form description: colours arrive unchanged, the menu lies above.
//!
//! `FS_SCENE_PICTURE=<path>` keeps the proof picture. Skipped (with a message) where there is no graphics adapter.
#![cfg(target_os = "linux")]

#[path = "support/engine.rs"]
#[allow(dead_code)]
mod engine;
#[path = "support/menu.rs"]
mod menu;
#[path = "support/modules.rs"]
#[allow(dead_code)]
mod modules;

use engine::{FakeEngine, Painter};
use fs_kernel_scene_frame::PixelFormat;
use menu::{SIZE, draw, draw_unstepped};

const PATCHES: [[u8; 3]; 3] = [[188, 188, 188], [255, 0, 0], [0, 0, 255]];

fn patches(bgra: bool) -> Painter {
    Box::new(move |x, _| {
        let [r, g, b] = PATCHES[(x * 3 / SIZE.0) as usize];
        if bgra { [b, g, r, 255] } else { [r, g, b, 255] }
    })
}

#[test]
fn the_three_patches_arrive_within_two_steps_per_channel() {
    for (format, bgra) in [
        (PixelFormat::Rgba8UnormSrgb, false),
        (PixelFormat::Bgra8UnormSrgb, true),
    ] {
        let engine = FakeEngine::new(format, patches(bgra));
        let Some(picture) = draw(Box::new(engine), false, None) else {
            return;
        };
        for (n, wanted) in (0u32..).zip(PATCHES) {
            let at = (SIZE.0 * (2 * n + 1) / 6, SIZE.1 - 40);
            let seen = picture.get_pixel(at.0, at.1).0;
            println!("patch {wanted:?} -> {:?}", &seen[..3]);
            for (seen, wanted) in seen.iter().zip(wanted) {
                assert!(seen.abs_diff(wanted) <= 2, "{seen} for {wanted}");
            }
        }
    }
}

#[test]
fn the_menu_lies_above_the_picture() {
    let engine = FakeEngine::new(PixelFormat::Rgba8UnormSrgb, patches(false));
    let Some(picture) = draw(Box::new(engine), true, None) else {
        return;
    };
    let under_the_menu = picture.get_pixel(60, 60).0;
    assert_ne!(&under_the_menu[..3], PATCHES[0]);
}

#[test]
fn drawing_the_view_is_what_steps_the_block() {
    let engine = FakeEngine::new(PixelFormat::Rgba8UnormSrgb, patches(false));
    let script = engine.script.clone();
    if draw_unstepped(Box::new(engine)).is_none() {
        return;
    }
    assert!(script.borrow().log.iter().any(|l| l.starts_with("open ")));
}

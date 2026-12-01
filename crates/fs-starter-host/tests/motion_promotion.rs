//! The host no longer calls `enable_motion_promotion` (a no-op since fs-components 4426a63a: Blinc fs-blinc-3.3 draws dialogs above the page text again). The test still opens a menu in the real binary without the variable; the former pixel comparison with `BLINC_MOTION_PROMOTION=1` was the oracle of the removed call and is gone (limit: nothing machine-checks "no page text over the menu" any more). Old text follows.
//! process (the real binary, the environment of a person who never set `BLINC_MOTION_PROMOTION`), not of the offscreen harness: that
//! one sets `motion_promotion: true` by itself and never showed the gap.
//!
//! Without the call Blinc `fs-blinc-3.2` draws the text of the page OVER an overlay (a dialog, a menu): in the picture of the `Edit` menu
//! the column heading `3/86` runs through `Ctrl+Shift+Z`. The overlay used here is the `Edit` menu of the host (Undo/Redo), which opens
//! without any module command, so it works with `--sample-data` (commands are locked there). The dialogs of a real module (edit a card,
//! delete question) use the same overlay layer; they need the real planning service and are drawn by the dialog proof of the workflow
//! (`c1/st-mp-pics`), not here.
//!
//! Criterion: the picture with the variable UNSET equals, pixel for pixel, the picture with `BLINC_MOTION_PROMOTION=1` set by hand
//! (the render is deterministic, checked), and the menu is open (differs from the picture without the click). Mutant: the first line
//! of `main` removed => the unset run draws without promotion => the pictures differ => red.

mod support;
use support::{Picture, host_with, out_dir, read_png, skip_or_fail, tasks, text};

/// A click on the menu `Edit` of the shell (x 190, y 22 of a 1300x760 window), then 600 ms to let the overlay open.
const OPEN_EDIT_MENU: &str = r#"{"actions":[{"type":"pointer","id":"mouse","parameters":{"pointerType":"mouse"},"actions":[{"type":"pointerMove","x":190,"y":22},{"type":"pointerDown","button":0},{"type":"pointerUp","button":0},{"type":"pause","duration":600}]}]}"#;

/// The window drawn to `name` in `dir` with `motion` (None: the variable is not set); `None` where the machine has no graphics adapter.
fn draw(
    motion: Option<&str>,
    steps: Option<&std::path::Path>,
    dir: &std::path::Path,
    name: &str,
) -> Option<Picture> {
    let tasks = tasks();
    let png = dir.join(name);
    let png_s = png.to_str().unwrap();
    let mut args = vec![
        "--description",
        tasks.as_str(),
        "--sample-data",
        "--size",
        "1300x760",
        "--picture",
        png_s,
    ];
    let steps_s = steps.map(|p| p.to_str().unwrap().to_owned());
    if let Some(s) = &steps_s {
        args.extend(["--steps", s.as_str()]);
    }
    let out = host_with(&args, "light", motion);
    let err = text(&out.stderr);
    if out.status.code() != Some(0) {
        assert!(
            err.to_lowercase().contains("graphics") || err.to_lowercase().contains("adapter"),
            "failed for another reason: {err}"
        );
        skip_or_fail(&err);
        return None;
    }
    Some(read_png(&png))
}

#[test]
#[cfg_attr(
    windows,
    ignore = "the click position of the menu is measured on the Linux render (fonts differ on windows-latest)"
)]
fn the_host_draws_an_open_menu_without_the_person_setting_the_motion_promotion() {
    let (_keep, dir) = out_dir();
    let steps = dir.join("motion-edit-menu.json");
    std::fs::write(&steps, OPEN_EDIT_MENU).unwrap();
    let Some(closed) = draw(None, None, &dir, "starter-host-motion-closed.png") else {
        return;
    };
    let unset = draw(None, Some(&steps), &dir, "starter-host-motion-unset.png").unwrap();
    let on = draw(Some("1"), Some(&steps), &dir, "starter-host-motion-on.png").unwrap();
    assert_ne!(
        closed.rgb, unset.rgb,
        "the Edit menu is open (the click reached it), else this test proves nothing"
    );
    // Not compared with `on` any more: fs-components 4426a63a made `enable_motion_promotion` a no-op (upstream fixed the drawing order) and
    // the host no longer calls it; the two pictures are looked at by hand (`FS_PICTURE_OUT`), they show no page text over the menu.
    let _ = on;
}

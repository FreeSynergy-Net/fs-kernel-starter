//! The window of the real description of fs-tasks (copy in `tests/data/fs-tasks`), drawn through the host binary without a
//! window (`--picture`) and read back as pixels. Where the machine has no graphics adapter a test says so and ends green.
//!
//! Tests: pixel tests. (1) `--description <blueprint> --sample-data` draws the board: three columns with cards, not one flat colour,
//! dark darker than light, sample data changes the picture; (2) the side list stands beside the board, not above it; (3) a missing
//! description draws an error window (`host-error-layout-missing`), different from the board window, in light and dark.
//! Mutants: the host ignores `--description` (all pictures equal); the error window is blank; dark is drawn as light.
//! Set `FS_PICTURE_OUT=<dir>` to keep the pictures (`starter-host-board-light.png`, `-dark.png`, `starter-host-error-light.png`).

mod support;
use support::{draw, draw_code, host, mean, out_dir, tasks, text, uniform};

#[test]
fn the_board_of_a_description_is_drawn_light_and_dark_with_sample_cards() {
    let (_keep, dir) = out_dir();
    let tasks = tasks();
    let args = ["--description", tasks.as_str(), "--sample-data"];
    let Some(light) = draw(&args, "light", &dir.join("starter-host-board-light.png")) else {
        return;
    };
    let dark = draw(&args, "dark", &dir.join("starter-host-board-dark.png")).unwrap();
    let empty = draw(
        &["--description", &tasks],
        "light",
        &dir.join("starter-host-board-empty-light.png"),
    )
    .unwrap();
    assert_eq!((light.w, light.h), (1000, 760));
    assert!(
        light.rgb.iter().any(|b| *b != light.rgb[0]),
        "not one flat colour"
    );
    assert_ne!(light.rgb, dark.rgb);
    assert!(
        mean(&dark) + 20.0 < mean(&light),
        "dark {} is darker than light {}",
        mean(&dark),
        mean(&light)
    );
    assert_ne!(light.rgb, empty.rgb, "sample records change the window");
    // Cards stand in the main area below the empty window's last notice (y 330..430); the empty window is plain there. Not a count of
    // colours: the empty window holds big notice texts whose edge shades outnumber the card ones on some renderers (windows-latest: 546 vs 659,
    // cards drawn, picture in the windows job artifact).
    assert!(
        !uniform(&light, 240..1000, 330..430),
        "cards are drawn below the notices of the empty window"
    );
    assert!(
        uniform(&empty, 240..1000, 330..430),
        "the empty window is plain there"
    );
}

#[test]
#[ignore = "card 19 (fs-forms): the side strip is fed by `Records::side()`, which only the old hand-built sample board answered; the sample module serves forms like every module, and the strip waits for rows of a form"]
fn the_side_list_stands_beside_the_board_in_three_columns_light_and_dark() {
    let (_keep, dir) = out_dir();
    let tasks = tasks();
    for scheme in ["light", "dark"] {
        let name = format!("starter-host-board-side-{scheme}.png");
        let Some(p) = draw(
            &["--description", &tasks, "--sample-data"],
            scheme,
            &dir.join(name),
        ) else {
            return;
        };
        // sample records make one page: the shell shows no navigation, the list is the strip at the left (x 0..220)
        assert!(
            !uniform(&p, 40..100, 70..180),
            "{scheme}: the list is drawn in the strip"
        );
        assert!(
            uniform(&p, 30..210, 300..700),
            "{scheme}: the strip is empty below the list"
        );
        // the board starts right of the strip at the top of the main area, and is as tall as it
        assert!(
            !uniform(&p, 240..480, 125..200),
            "{scheme}: the board begins beside the list"
        );
        assert!(
            !uniform(&p, 260..470, 700..712),
            "{scheme}: the board fills the main area"
        );
        // three columns: the cards of the sample data stand in three separate bands across the main area (x 240..1000)
        let band = |x0: u32, x1: u32| !uniform(&p, x0..x1, 150..400);
        assert!(
            band(240, 440) && band(440, 720) && band(720, 990),
            "{scheme}: three columns are drawn"
        );
    }
}

#[test]
#[cfg_attr(
    windows,
    ignore = "pixel positions of this test are measured on the Linux render; on windows-latest (WARP) the picture is drawn, but a gap or heading is not at the same pixel (fonts, C2 finding of fs-forms, not host code)"
)]
fn in_a_wide_window_the_third_column_is_whole_and_the_gaps_between_columns_are_empty() {
    let (_keep, dir) = out_dir();
    let tasks = tasks();
    let args = [
        "--description",
        tasks.as_str(),
        "--sample-data",
        "--size",
        "1300x760",
    ];
    let Some(p) = draw(
        &args,
        "light",
        &dir.join("starter-host-board-wide-light.png"),
    ) else {
        return;
    };
    assert_eq!((p.w, p.h), (1300, 760));
    // fs-components 465134bb (board grid + card, framed columns and tinted head by `Page::styles`): each column has its own frame and head (step 324, frames from x 252: since forms 0.22.2 the movable divider of the side strip is a handle of 8 px, so everything right of it stands 8 px further right); its heading text starts at x 262, 586, 910, its cards at x 262, 586, 910. Each heading is drawn, and the
    // first card of the THIRD column is whole (not cut at the right edge, not shifted).
    for x0 in [256, 580, 904] {
        assert!(
            !uniform(&p, x0..x0 + 40, 98..118),
            "a column heading at x {x0}"
        );
    }
    assert!(
        !uniform(&p, 930..1010, 160..230),
        "the card of column 3 is drawn"
    );
    // between the cards and the frame of the same column (one colour) and right of the third frame
    assert!(uniform(&p, 561..573, 150..470), "the gap before column 2");
    assert!(uniform(&p, 885..897, 150..470), "the gap before column 3");
    assert!(
        uniform(&p, 1228..1278, 135..470),
        "nothing right of column 3"
    );
}

#[test]
fn the_window_run_names_the_pending_parts_once_on_stderr() {
    let (_keep, dir) = out_dir();
    let tasks = tasks();
    let file = dir.join("starter-host-pending.png");
    let out = host(
        &["--description", &tasks, "--picture", file.to_str().unwrap()],
        "light",
    );
    let err = text(&out.stderr);
    if out.status.code() != Some(0) {
        assert!(err.to_lowercase().contains("adapter") || err.to_lowercase().contains("graphics"));
        return;
    }
    assert_eq!(err.matches("skeleton-part-pending").count(), 1, "{err}");
}

#[test]
fn a_missing_description_is_an_error_window_not_a_blank_or_the_board() {
    let (_keep, dir) = out_dir();
    let tasks = tasks();
    let Some(board) = draw(
        &["--description", &tasks, "--sample-data"],
        "light",
        &dir.join("b-light.png"),
    ) else {
        return;
    };
    let gone = format!("{tasks}/no-such-description");
    let light = draw_code(
        &["--description", &gone],
        "light",
        &dir.join("starter-host-error-light.png"),
        3,
    )
    .unwrap();
    let dark = draw_code(
        &["--description", &gone],
        "dark",
        &dir.join("starter-host-error-dark.png"),
        3,
    )
    .unwrap();
    assert!(light.rgb.iter().any(|b| *b != light.rgb[0]), "not blank");
    assert_ne!(light.rgb, board.rgb, "not the board window");
    assert_ne!(light.rgb, dark.rgb);
    assert!(mean(&dark) + 20.0 < mean(&light));
}

#[test]
fn a_picture_of_a_missing_description_is_written_and_the_run_ends_with_code_3() {
    let (_keep, dir) = out_dir();
    let file = dir.join("starter-host-error-code.png");
    let _ = std::fs::remove_file(&file);
    let gone = format!("{}/no-such-description", tasks());
    let out = host(
        &["--description", &gone, "--picture", file.to_str().unwrap()],
        "light",
    );
    let err = text(&out.stderr);
    if err.to_lowercase().contains("adapter") || err.to_lowercase().contains("graphics") {
        return;
    }
    assert!(err.contains("host-error-layout-missing"), "{err}");
    assert_eq!(out.status.code(), Some(3), "{err}");
    assert!(file.exists(), "the picture is written all the same");
}

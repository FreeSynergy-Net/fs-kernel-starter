//! A select takes the width its place gives: in a narrow side column (172 px) nothing of it stands past the edge, in a wide place it
//! keeps its preferred 260 px. Through the form view, the way a host draws it. Pictures are kept when `FS_COMP_SHOTS` names a
//! directory.
//!
//! Tests: pixel tests. Mutants (each makes a test fail): the view does not hand its width on; the trigger has a fixed width again;
//! the widest width is a constant of the code again (a theme's `--select-width` changes nothing).
//!
//! Limit (Blinc, not changed here): a chip of the list of several choices does not shorten, so a very long name in it still stands
//! past a narrow column; that test uses a short name.

mod common;
mod select_form_rig;

use blinc_layout::div::div;
use common::{Input, draw_tree, extent_x, frame, ink, layout_with, serial};
use fs_components_styles::styles::block_tokens;
use fs_components_styles::{StyleId, style};
use fs_components_widgets::select::{Entry, Labels, Props, STYLES, Select};
use select_form_rig::{places, rig};

const W: u32 = 420;
const H: u32 = 90;
const PAGE: (f32, f32) = (420.0, 90.0);

/// The right end of what is drawn when the place gives `room` pixels.
fn right_end(rows: &[(&str, &str)], room: f32, name: &str) -> u32 {
    right_end_themed(rows, room, "", name)
}

/// Like [`right_end`], with the tokens of the Admin style before the sheet of the block (as in a window) and `theme` rules after it.
fn right_end_themed(rows: &[(&str, &str)], room: f32, theme: &str, name: &str) -> u32 {
    let r = rig(&places()[0], true, rows);
    let page = div().child(r.mounted.build(room, PAGE.1));
    let sheet = format!(
        "{}{}{STYLES}{theme}",
        blinc_layout::ua_styles::UA_STYLES,
        block_tokens::sheet(style(StyleId::Admin))
    );
    let tree = layout_with(page, PAGE.0, PAGE.1, &sheet);
    let img = draw_tree(&tree, W, H, name);
    extent_x(&img, 0, H).expect("something is drawn").1
}

const LONG: &str = "Allotment garden of the neighbourhood";

#[test]
fn a_narrow_column_is_not_overrun() {
    let _g = serial();
    let two = [("urn:x:1", LONG), ("urn:x:2", "Two")];
    for (rows, name) in [
        (&two[..1], "select-narrow-chosen.png"),
        (&two[..], "select-narrow-several.png"),
        (&two[..0], "select-narrow-empty.png"),
    ] {
        let end = right_end(rows, 172.0, name);
        assert!(end < 172, "{name}: drawn up to {end}");
        assert!(
            end > 150,
            "{name}: the control uses the column, up to {end}"
        );
    }
}

#[test]
fn a_wide_place_keeps_the_preferred_width() {
    let _g = serial();
    let end = right_end(&[("urn:x:1", "Home")], 400.0, "select-wide.png");
    assert!((250..260).contains(&end), "drawn up to {end}");
}

#[test]
fn a_theme_sets_the_widest_a_select_grows() {
    let _g = serial();
    let one = [("urn:x:1", "Home")];
    let narrower = ":root { --select-width: 200px; }";
    for (rows, name) in [
        (&one[..], "select-themed-chosen.png"),
        (&one[..0], "select-themed-empty.png"),
    ] {
        let end = right_end_themed(rows, 400.0, narrower, name);
        assert!((190..200).contains(&end), "{name}: drawn up to {end}");
    }
    let wider = ":root { --select-width: 320px; }";
    let end = right_end_themed(&one, 400.0, wider, "select-themed-wider.png");
    assert!((310..320).contains(&end), "wider: drawn up to {end}");
    let end = right_end_themed(&one, 172.0, wider, "select-themed-column.png");
    assert!((150..172).contains(&end), "the place still counts: {end}");
}

#[test]
fn several_choices_and_the_typed_name_follow_the_theme_too() {
    let _g = serial();
    for (props, name) in [
        (
            Props::default().multiple(true),
            "select-themed-multiple.png",
        ),
        (Props::default().suggest(true), "select-themed-suggest.png"),
    ] {
        for (theme, widest) in [("", 260), (":root { --select-width: 200px; }", 200)] {
            let s = Select::new(
                "boards",
                &Labels::default(),
                vec![Entry::new("urn:b:1", "Home")],
                props,
            )
            .fit(400.0);
            s.choose("urn:b:1");
            let sheet = format!("{}{STYLES}{theme}", blinc_layout::ua_styles::UA_STYLES);
            let tree = layout_with(div().w(400.0).child(s.build()), PAGE.0, PAGE.1, &sheet);
            let img = draw_tree(&tree, W, H, name);
            // against the empty far corner: the control of these two starts in the near one
            let page = img.get_pixel(W - 2, H - 2).0;
            let end = (0..W)
                .rfind(|&x| ink(&img, (x, 0, 1, H), page) > 0)
                .expect("something is drawn");
            assert!(
                (widest - 10..widest).contains(&end),
                "{name} {widest}: drawn up to {end}"
            );
        }
    }
}

#[test]
fn a_select_without_a_place_takes_the_themes_width() {
    let _g = serial();
    for (theme, widest) in [("", 260), (":root { --select-width: 200px; }", 200)] {
        let s = Select::new(
            "boards",
            &Labels::default(),
            vec![Entry::new("urn:b:1", "Home")],
            Props::default(),
        );
        let sheet = format!("{}{STYLES}{theme}", blinc_layout::ua_styles::UA_STYLES);
        let tree = layout_with(s.build(), PAGE.0, PAGE.1, &sheet);
        let img = draw_tree(&tree, W, H, "select-unfitted.png");
        let page = img.get_pixel(W - 2, H - 2).0;
        let end = (0..W)
            .rfind(|&x| ink(&img, (x, 0, 1, H), page) > 0)
            .expect("something is drawn");
        assert!((widest - 10..widest).contains(&end), "{widest}: {end}");
    }
}

/// The open list of several choices is not wider than its control, also in a wide place.
#[test]
fn the_open_list_of_several_choices_is_capped_too() {
    let _g = serial();
    for (theme, widest) in [("", 260.0), (":root { --select-width: 200px; }", 200.0)] {
        let s = Select::new(
            "boards",
            &Labels::default(),
            vec![Entry::new("urn:b:1", "Home")],
            Props::default().multiple(true),
        )
        .id("s")
        .fit(400.0);
        let sheet = format!("{}{STYLES}{theme}", blinc_layout::ua_styles::UA_STYLES);
        let mut tree = layout_with(div().w(400.0).child(s.build()), 500.0, 400.0, &sheet);
        let node = tree.query_by_id("s-control").expect("control");
        let b = tree.get_absolute_bounds(node).expect("bounds");
        Input::new().click_at(&mut tree, b.x + 100.0, b.y + 16.0);
        frame(&mut tree, 500.0, 400.0);
        frame(&mut tree, 500.0, 400.0);
        let row = tree.query_by_id("s-option-urn:b:1").expect("open list");
        let row = tree.get_absolute_bounds(row).expect("bounds");
        let end = row.x + row.width;
        assert!(
            end <= widest && end > widest - 40.0,
            "{widest}: the row ends at {end}"
        );
    }
}

#[test]
fn several_choices_and_the_typed_name_fit_too() {
    let _g = serial();
    for (props, name) in [
        (
            Props::default().multiple(true),
            "select-narrow-multiple.png",
        ),
        (Props::default().suggest(true), "select-narrow-suggest.png"),
    ] {
        let s = Select::new(
            "boards",
            &Labels::default(),
            vec![Entry::new("urn:b:1", "Home")],
            props,
        )
        .fit(172.0);
        s.choose("urn:b:1");
        let sheet = format!("{}{STYLES}", blinc_layout::ua_styles::UA_STYLES);
        let tree = layout_with(div().w(172.0).child(s.build()), PAGE.0, PAGE.1, &sheet);
        let img = draw_tree(&tree, W, H, name);
        // the control is filled and framed: against the empty far corner of the page
        let page = img.get_pixel(W - 2, H - 2).0;
        assert!(
            ink(&img, (0, 0, 172, H), page) > 0,
            "{name}: something is drawn"
        );
        assert_eq!(ink(&img, (172, 0, W - 172, H), page), 0, "{name}");
    }
}

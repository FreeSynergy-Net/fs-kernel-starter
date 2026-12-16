//! `lightbox` over records, through its `FormView` and the real window input: it shows what the page chose, a step chooses, the
//! picture sends `activate` and `menu`, and it has no close.
//!
//! Tests: the router and hit test of a window (`common::Input`) and the page of `record_rig`. The picture is kept when
//! `FS_COMP_SHOTS` names a directory (`lightbox-view.png`).
//!
//! Mutants (each must turn a test red):
//! - `follow` is not called in `build`                    -> `it_shows_what_the_page_chose`
//! - a step is not told to the page (`on_outcome`)        -> `a_step_chooses_the_record`
//! - the stage binds no click or no right click           -> `the_picture_sends_activate_and_menu`
//! - `LightBox::press` leaves out the words of the record -> `the_picture_sends_activate_and_menu`
//! - `embedded` keeps the close button or the Escape key  -> `a_place_of_a_page_has_no_close`
//! - `refresh` does not call `drop_removed`               -> `a_removed_record_is_no_choice_any_more`
//! - a record without preview is left out of `slides`     -> `every_record_is_a_slide`

mod common;
mod record_rig;

use common::{Input, Scratch, draw_settled, layout, serial, size_of, write_png};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::keys::Key;
use fs_components_core::page_scope::PageScope;
use fs_components_core::states::Load;
use fs_components_widgets::Media;
use fs_components_widgets::lightbox::form_view::{View, slides};
use record_rig::{Rig, rig_over};

fn input(records: &[(&str, &str)]) -> FormInput {
    FormInput {
        form: "tiles@1.1.0".to_owned(),
        rows: records
            .iter()
            .map(|(k, file)| FormRow::of(k, &[("label", &format!("Shot {k}")), ("preview", file)]))
            .collect(),
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

fn two() -> FormInput {
    input(&[("a", "/none/a.png"), ("b", "/none/b.png")])
}

fn rig() -> Rig {
    rig_over(&View, false, two())
}

fn tree(rig: &Rig) -> blinc_layout::renderer::RenderTree {
    layout(rig.mounted.build(600.0, 400.0), 600.0, 400.0)
}

#[test]
fn every_record_is_a_slide() {
    let mut given = two();
    given.rows.push(FormRow::of("c", &[]));
    assert_eq!(
        slides(&given),
        [
            Media::picture("a", "/none/a.png", "Shot a"),
            Media::picture("b", "/none/b.png", "Shot b"),
            Media::other("c", "c"),
        ]
    );
}

#[test]
fn it_shows_what_the_page_chose() {
    let _g = serial();
    let rig = rig();
    rig.scope.choose("people", Some("b"));
    let mut drawn = tree(&rig);
    Input::new().click(&mut drawn, "fs-lightbox-stage");
    assert_eq!(rig.logged(), ["activate b"]);
}

#[test]
fn a_step_chooses_the_record() {
    let _g = serial();
    let rig = rig();
    let mut drawn = tree(&rig);
    assert_eq!(rig.chosen(), None, "showing chooses nothing");
    Input::new().click(&mut drawn, "fs-lightbox-next");
    assert_eq!(rig.chosen().as_deref(), Some("b"));
    assert!(rig.mounted.key(Key::Left));
    assert_eq!(rig.chosen().as_deref(), Some("a"));
    assert!(rig.logged().is_empty(), "a step sends no command");
}

#[test]
fn the_picture_sends_activate_and_menu() {
    let _g = serial();
    let rig = rig();
    let mut drawn = tree(&rig);
    Input::new().click(&mut drawn, "fs-lightbox-stage");
    Input::new().right_click(&mut drawn, "fs-lightbox-stage");
    assert!(rig.mounted.key(Key::Enter));
    assert!(rig.mounted.key(Key::Other(93)), "the Menu key");
    assert_eq!(
        rig.logged(),
        ["activate a", "menu a", "activate a", "menu a"]
    );
    assert_eq!(rig.chosen().as_deref(), Some("a"));
}

#[test]
fn a_place_of_a_page_has_no_close() {
    let _g = serial();
    let rig = rig();
    let drawn = tree(&rig);
    assert!(size_of(&drawn, "fs-lightbox-next").0 > 0.0);
    assert!(drawn.query_by_id("fs-lightbox-close").is_none());
    assert!(!rig.mounted.key(Key::Escape), "Escape stays the window's");
}

#[test]
fn a_removed_record_is_no_choice_any_more() {
    let _g = serial();
    let rig = rig();
    rig.scope.choose("people", Some("b"));
    rig.mounted.refresh(two());
    assert_eq!(rig.chosen().as_deref(), Some("b"));
    rig.mounted.refresh(input(&[("a", "/none/a.png")]));
    assert_eq!(rig.chosen(), None);
}

#[test]
fn the_chosen_picture_is_drawn() {
    let _g = serial();
    let scratch = Scratch::new("lightbox-view");
    let a = write_png(&scratch, "a.png", 160, 90, [200, 60, 60]);
    let b = write_png(&scratch, "b.png", 160, 90, [40, 130, 90]);
    let rig = rig_over(&View, false, input(&[("a", &a), ("b", &b)]));
    rig.scope.choose("people", Some("b"));
    let img = draw_settled(
        rig.mounted.build(600.0, 400.0),
        600,
        400,
        "lightbox-view.png",
    );
    let [r, g, _, _] = img.get_pixel(300, 200).0;
    assert!(g > r, "the picture of b is in the middle, not that of a");
}

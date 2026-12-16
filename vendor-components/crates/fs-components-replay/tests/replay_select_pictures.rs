//! The select under the window's way of keeping and discarding builds (Blinc 3.4): it is made inside a build and kept, as a
//! mounted form does it; after further builds and resizes the list of several choices and the typed name still react.
//!
//! Pattern: none (tests). `blinc_recorder::Headless` disposes the scope of a merged build as a window does.
//! Limit: it does not catch a signal made in a build and kept (a mutant of that kind passed here, because a build that draws
//! something new is kept); that rule is checked by `fs-components-widgets/src/select/inner_tests.rs`.
//! Needs a graphics adapter and the feature `headless`; without an adapter the tests say so and return.
#![cfg(feature = "headless")]
#![allow(clippy::pedantic)]

use std::sync::{Arc, OnceLock};

use blinc_layout::div::div;
use blinc_recorder::Headless;
use blinc_theme::ColorScheme;
use fs_components_widgets::select::{Entry, Labels, Props, STYLES, Select};

static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn mounted(props: Props) -> Option<(Headless, Arc<OnceLock<Select>>)> {
    if !Headless::available() {
        eprintln!("no GPU adapter: skipped");
        return None;
    }
    fs_components_widgets::live::set_min_gap_ms(0);
    let mut ui = Headless::new(500, 400).ok()?;
    ui.theme(
        fs_components_render::host_theme_bundle().with_css(STYLES.to_owned()),
        ColorScheme::Light,
    );
    let kept = Arc::new(OnceLock::new());
    let in_build = Arc::clone(&kept);
    ui.mount(move |_| {
        let select = in_build.get_or_init(|| {
            let entries = vec![
                Entry::new("b1", "Home"),
                Entry::new("b2", "Work"),
                Entry::new("b3", "Club"),
            ];
            Select::new("boards", &Labels::default(), entries, props).id("s")
        });
        div().child(select.build())
    });
    ui.settle();
    Some((ui, kept))
}

/// Builds that merge into the tree: each disposes scopes of earlier ones.
fn rebuild_a_few_times(ui: &mut Headless) {
    for width in [520, 500, 540, 500] {
        ui.resize(width, 400);
        ui.settle();
    }
}

#[test]
fn the_list_of_several_choices_still_reacts_after_merged_builds() {
    let _one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some((mut ui, kept)) = mounted(Props::default().multiple(true)) else {
        return;
    };
    rebuild_a_few_times(&mut ui);
    ui.click(".cn-combobox-trigger");
    ui.settle();
    ui.click("#s-option-b3");
    ui.settle();
    rebuild_a_few_times(&mut ui);
    ui.click("#s-option-b1");
    ui.settle();
    let select = kept.get().expect("made");
    assert_eq!(select.chosen(), ["b1", "b3"]);
    assert!(ui.find(".cn-combobox-chip").is_some(), "chips are drawn");
    // the search field of the open list still takes text and narrows the rows
    ui.click(".cn-combobox-search");
    ui.type_text("Wor");
    ui.settle();
    assert!(ui.find("#s-option-b2").is_some());
    assert!(ui.find("#s-option-b1").is_none(), "the search narrows");
}

#[test]
fn the_typed_name_still_takes_the_suggestion_after_merged_builds() {
    let _one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some((mut ui, kept)) = mounted(Props::default().suggest(true)) else {
        return;
    };
    rebuild_a_few_times(&mut ui);
    ui.click("#s-field");
    ui.type_text("Wo");
    ui.settle();
    rebuild_a_few_times(&mut ui);
    assert!(ui.find(".blinc-input-suggestion").is_some());
    ui.key(39);
    ui.settle();
    assert_eq!(kept.get().expect("made").chosen(), ["b2"]);
}

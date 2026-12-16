//! The mark stays seen with its word when the icon set does not have the name of its symbol; the symbol is drawn only when a set has it.
//!
//! Mutants (each must turn the test red): the mark leaves its word out without a symbol; an unknown name draws the unknown-file picture.
//!
//! Pattern: Test over the built element tree.

use std::sync::Arc;

use blinc_layout::div::div;
use blinc_layout::prelude::RenderTree;
use fs_components_core::actor_mark::{Mark, element};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::{DrawCtx, PlaceInfo};
use fs_components_core::form_write::NoWrite;
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_words::Locale;

fn mark(kind: &str) -> Mark {
    let ctx = DrawCtx::new(
        PlaceInfo::default(),
        (StyleId::Admin, false),
        Arc::new(str::to_owned),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new(|| FormInput {
            form: "rows@1.0.0".to_owned(),
            rows: Vec::new(),
            channels: Vec::new(),
            may: Vec::new(),
            load: Load::Ready,
            heads: None,
        }),
    );
    Mark::of(&FormRow::of("urn:x:a", &[("mark", kind)]), &ctx).expect("marked")
}

/// The parts of the drawn mark: all of them, and those that are its word.
fn parts(mark: &Mark) -> (usize, usize) {
    let page = div().id("page").w(300.0).h(100.0).child(element(mark));
    let mut tree = RenderTree::from_element(&page);
    tree.compute_layout(300.0, 100.0);
    let registry = tree.element_registry();
    let root = tree.query_by_id("page").expect("the page");
    let nodes = registry.get_descendants(root);
    let outer = nodes
        .iter()
        .find(|n| registry.has_class(**n, "fs-actor-mark"))
        .expect("the mark");
    let inside = registry.get_descendants(*outer);
    let words = inside
        .iter()
        .filter(|n| registry.has_class(**n, "fs-actor-mark-text"))
        .count();
    (inside.len(), words)
}

#[test]
fn the_word_stands_without_a_symbol_and_beside_one() {
    blinc_theme::ThemeState::init(
        fs_components_render::host_theme_bundle(),
        blinc_theme::ColorScheme::Light,
    );
    // no icon theme is chosen, and the built-in set has no `computer`
    let ai = mark("core.ai");
    assert_eq!((ai.word(), ai.icon().as_str()), ("AI", "computer"));
    assert_eq!(parts(&ai), (1, 1));
    // `dialog-information` is a name the built-in set has: the symbol is there, and the word too
    let other = mark("de.verein");
    assert_eq!(other.icon().as_str(), "dialog-information");
    let (all, words) = parts(&other);
    assert!(all > 1, "no symbol beside the word");
    assert_eq!(words, 1);
}

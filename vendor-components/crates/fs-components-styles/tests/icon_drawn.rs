//! Our drawn glyphs as an adapter of the port `Icons`: the conformance kit and the way from the old enum to a name.
//!
//! Pattern: none (tests).
#![cfg(feature = "conformance")]

use fs_components_styles::{
    Glyph, IconLookup, IconName, IconPicture, IconSize, Icons, StyleId, icons_kit, style,
};

#[test]
fn the_drawn_set_conforms() {
    let breaches = icons_kit::check(
        &style(StyleId::Admin).icons,
        IconName::new("folder"),
        IconName::new("folder-new"),
        IconName::new("nothing-here"),
    );
    assert_eq!(breaches, []);
}

#[test]
fn every_old_glyph_is_found_by_its_name_in_the_colour_of_the_text() {
    let set = style(StyleId::Admin).icons;
    for glyph in Glyph::ALL {
        let IconLookup::Found(found) = set.icon(IconName::from(glyph), IconSize::pixels(16)) else {
            panic!("{glyph:?}");
        };
        assert!(found.is_exact(), "{glyph:?}");
        assert!(matches!(found.picture(), IconPicture::Vector(svg) if svg.takes_text_colour()));
    }
}

//! The theme folder as an adapter of the port `Icons`: the conformance kit and what is particular to files.

use std::path::PathBuf;

use fs_components_core::icon_theme::IconTheme;
use fs_components_styles::{IconLookup, IconName, IconPicture, IconSize, Icons, icons_kit};

/// A theme with an SVG and a longer form of its name, one file that only pretends to be one, and one PNG signature.
fn theme(tag: &str) -> (PathBuf, IconTheme) {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("icon-lookup-{tag}"));
    let dir = base.join("t/scalable");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        base.join("t/index.theme"),
        "[Icon Theme]\nName=t\nDirectories=scalable\n\n[scalable]\nSize=24\nType=Scalable\nMinSize=8\nMaxSize=64\n",
    )
    .unwrap();
    std::fs::write(dir.join("edit-copy.svg"), "<svg fill=\"currentColor\"/>").unwrap();
    std::fs::write(dir.join("edit-copy-rtl.svg"), "<svg/>").unwrap();
    std::fs::write(dir.join("broken.svg"), "no picture").unwrap();
    std::fs::write(dir.join("photo.png"), b"\x89PNG\r\n\x1a\n").unwrap();
    let theme = IconTheme::open(std::slice::from_ref(&base), "t").unwrap();
    (base, theme)
}

#[test]
fn the_theme_folder_conforms() {
    let (_, theme) = theme("kit");
    let breaches = icons_kit::check(
        &theme,
        IconName::new("edit-copy"),
        IconName::new("edit-copy-rtl"),
        IconName::new("nothing-here"),
    );
    assert_eq!(breaches, []);
}

#[test]
fn the_answer_is_the_picture_or_the_gap() {
    let (_, theme) = theme("files");
    let ask = |name| theme.icon(IconName::new(name), IconSize::pixels(16));
    let IconLookup::Found(copy) = ask("edit-copy") else {
        panic!("edit-copy is there");
    };
    assert!(matches!(copy.picture(), IconPicture::Vector(svg) if svg.takes_text_colour()));
    assert!(matches!(
        ask("photo"),
        IconLookup::Found(found) if matches!(found.picture(), IconPicture::Raster(_))
    ));
    assert!(matches!(ask("broken"), IconLookup::Missing(_)));
}

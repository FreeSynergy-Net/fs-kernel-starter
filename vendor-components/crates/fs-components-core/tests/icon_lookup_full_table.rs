//! A fallback needs no new name: with the table of names read from data full, the set still answers. Its own test binary,
//! because the table is one per process.

use std::path::PathBuf;

use fs_components_core::icon_theme::IconTheme;
use fs_components_styles::{IconLookup, IconName, IconNameProblem, IconSize, Icons};

#[test]
fn a_fallback_is_found_when_no_further_name_can_be_read() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("icon-lookup-full");
    let dir = base.join("t/scalable");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        base.join("t/index.theme"),
        "[Icon Theme]\nName=t\nDirectories=scalable\n\n[scalable]\nSize=24\nType=Scalable\n",
    )
    .unwrap();
    std::fs::write(dir.join("edit-copy.svg"), "<svg/>").unwrap();
    let theme = IconTheme::open(std::slice::from_ref(&base), "t").unwrap();
    let full = (0..100_000).find_map(|i| IconName::parse(&format!("filler{i}")).err());
    assert_eq!(full, Some(IconNameProblem::TooMany));

    let answer = theme.icon(IconName::new("edit-copy-symbolic"), IconSize::pixels(24));
    assert!(matches!(
        answer,
        IconLookup::Found(found) if found.answered_as() == IconName::new("edit-copy")
    ));
}

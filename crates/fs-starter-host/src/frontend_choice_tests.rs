//! The frontend that opens without a word: stored choice, alias, unknown id, nothing stored.
//!
//! Pattern: none - tests.

use super::*;

/// A preference with a fixed stored id (the settings are not asked here).
struct Stored(Option<&'static str>);

impl Preference for Stored {
    fn frontend(&self, _: &ProgramName) -> Option<FrontendId> {
        self.0.and_then(FrontendId::parse)
    }
}

const SCAFFOLD: &str = r#"
[program]
name = "calendars"

[[frontend]]
standard = "calendar"

[[frontend]]
standard = "board"

[[frontend-alias]]
from = "calendar-week"
to = "calendar"

[[frontend-alias]]
from = "gone"
to = "not-in-the-package"
"#;

fn package() -> Package {
    let dir = tempfile::tempdir().expect("folder");
    std::fs::write(dir.path().join("scaffold.toml"), SCAFFOLD).expect("written");
    crate::package::read(dir.path())
        .expect("read")
        .expect("a package")
}

fn settle(stored: Option<&'static str>) -> Settled {
    FrontendChoice::of(&package())
        .settle(&Stored(stored))
        .expect("the package names frontends")
}

#[test]
fn a_stored_choice_of_the_package_is_used() {
    let got = settle(Some("board"));
    assert_eq!((got.id.as_str(), got.notice), ("board", None));
}

#[test]
fn nothing_stored_opens_the_standard_frontend_without_a_line() {
    let got = settle(None);
    assert_eq!((got.id.as_str(), got.notice), ("calendar", None));
}

#[test]
fn an_old_id_resolves_through_the_alias_of_the_package_without_a_line() {
    let got = settle(Some("calendar-week"));
    assert_eq!((got.id.as_str(), got.notice), ("calendar", None));
}

#[test]
fn an_unknown_id_opens_the_standard_frontend_and_says_so() {
    let got = settle(Some("ghost"));
    assert_eq!(got.id, "calendar", "a window always opens");
    let line = got.notice.expect("a line");
    assert!(line.starts_with("fs-starter: yellow "), "{line}");
    assert!(line.contains("frontend-choice-unknown"), "{line}");
    assert!(line.contains("frontend=ghost") && line.contains("fallback=calendar"));
}

#[test]
fn an_alias_to_a_frontend_the_package_does_not_have_is_not_followed() {
    let got = settle(Some("gone"));
    assert_eq!(got.id, "calendar");
    assert!(got.notice.is_some(), "the alias target is checked too");
}

#[test]
fn a_package_without_frontends_settles_nothing() {
    let dir = tempfile::tempdir().expect("folder");
    std::fs::write(
        dir.path().join("scaffold.toml"),
        "[program]\nname = \"x\"\n",
    )
    .expect("written");
    let package = crate::package::read(dir.path())
        .expect("read")
        .expect("a package");
    assert_eq!(
        FrontendChoice::of(&package).settle(&Stored(Some("a"))),
        None
    );
}

#[test]
fn the_ids_a_stored_value_may_hold_are_the_frontends_then_the_old_ids_once() {
    let package = package();
    assert_eq!(
        FrontendChoice::of(&package).readable(),
        ["calendar", "board", "calendar-week", "gone"]
    );
}

#[test]
fn a_broken_alias_row_refuses_the_package() {
    let dir = tempfile::tempdir().expect("folder");
    let text = "[program]\nname = \"x\"\n[[frontend]]\nstandard = \"a\"\n[[frontend-alias]]\nfrom = \"b\"\n";
    std::fs::write(dir.path().join("scaffold.toml"), text).expect("written");
    let refused = crate::package::read(dir.path()).expect_err("refused");
    assert!(refused.contains("frontend-alias-incomplete"), "{refused}");
}

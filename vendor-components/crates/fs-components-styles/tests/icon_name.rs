//! Tests of the value object `IconName`.

use fs_components_styles::{IconName, IconNameProblem};

#[test]
fn a_name_is_read_once_and_written_as_the_catalog_writes_it() {
    let read = IconName::from_catalog("icon.document-save").unwrap();
    assert_eq!(read, IconName::new("document-save"));
    assert_eq!(read.as_str(), "document-save");
    assert_eq!(read.to_string(), "icon.document-save");
    assert_eq!(
        IconName::parse("document-save").unwrap().as_str().as_ptr(),
        read.as_str().as_ptr()
    );
    for standard in [
        "image-svg+xml",
        "net.freesynergy.Starter",
        "x-office-calendar",
    ] {
        assert!(IconName::parse(standard).is_ok(), "{standard}");
    }
}

#[test]
fn what_is_no_name_is_told_why_and_can_never_leave_the_set() {
    use IconNameProblem::{BadCharacter, BadStart, Empty, NotAnIcon, TooLong};
    for (written, why) in [
        ("", Empty),
        ("../secret", BadStart),
        ("-symbolic", BadStart),
        ("a/b", BadCharacter),
        ("a\\b", BadCharacter),
        ("document save", BadCharacter),
        ("müll", BadCharacter),
    ] {
        assert_eq!(IconName::parse(written), Err(why), "{written}");
    }
    assert_eq!(IconName::parse(&"a".repeat(97)), Err(TooLong));
    assert!(IconName::parse(&"a".repeat(96)).is_ok());
    assert_eq!(IconName::from_catalog("document-save"), Err(NotAnIcon));
}

#[test]
fn the_shorter_name_is_the_part_before_the_last_dash() {
    let walk: Vec<&str> =
        std::iter::successors(Some(IconName::new("edit-copy-symbolic")), |n| n.shorter())
            .map(IconName::as_str)
            .collect();
    assert_eq!(walk, ["edit-copy-symbolic", "edit-copy", "edit"]);
    assert_eq!(IconName::new("net.freesynergy.Starter").shorter(), None);
}

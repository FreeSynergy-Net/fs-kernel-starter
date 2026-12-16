//! The data file of the owner kinds: what is refused, and that it holds exactly the named kinds.
//!
//! Pattern: Specification - each test states one rule the shipped data must meet.
use super::*;

fn entry(key: &str, prefix: &str, root: &str) -> String {
    format!("[[kind]]\nkey = \"{key}\"\nprefix = \"{prefix}\"\nroot = \"{root}\"\n")
}

#[test]
fn broken_data_is_refused_as_a_whole() {
    let good = entry("a", "a", "/a");
    assert!(read(&good).is_some());
    for bad in [
        entry("a", "b", "/b"),
        entry("b", "a", "/b"),
        entry("b", "B", "/b"),
        entry("b", "b.c", "/b"),
        entry("b", "", "/b"),
        entry("b", "b", "usr/b"),
        entry("", "b", "/b"),
        entry("b", "b", "/b") + "more = 1\n",
    ] {
        assert!(read(&format!("{good}{bad}")).is_none(), "{bad}");
    }
}

/// Every name in the code has its entry in the data, and every entry a name: no kind comes in by data alone.
#[test]
fn the_names_and_the_data_are_the_same_set() {
    use crate::names::OwnerKind as K;
    let named = [
        K::Framework,
        K::Module,
        K::Theme,
        K::Program,
        K::Frontend,
        K::Motion,
        K::SoundTheme,
    ];
    assert_eq!(K::all(), named);
    assert_eq!(owner_kinds().len(), named.len());
}

//! Proves: `--modules` keeps the system folder in the list, `--only-modules` drops it, any other word is none of the two.
//!
//! Pattern: none (plain tests of a value object).

use super::*;

/// An absolute folder of this OS (a drive letter on Windows): `dir()` makes a path absolute, so the expected value must be one already.
fn there(name: &str) -> PathBuf {
    std::env::temp_dir().join(name)
}

#[test]
fn the_adding_word_keeps_the_system_folder_in_the_list() {
    let got = ModulesDir::of(FLAG_ADD, there("m"))
        .unwrap()
        .folders(Some(&there("sys")));
    assert_eq!(got.bundled, there("m"));
    assert_eq!(got.system, Some(there("sys")));
}

#[test]
fn the_replacing_word_leaves_the_system_folder_out() {
    let got = ModulesDir::of(FLAG_ONLY, there("m"))
        .unwrap()
        .folders(Some(&there("sys")));
    assert_eq!(got.bundled, there("m"));
    assert_eq!(got.system, None);
}

#[test]
fn a_system_that_is_not_there_stays_not_there_and_other_words_are_none_of_the_two() {
    assert_eq!(
        ModulesDir::of(FLAG_ADD, "/m").unwrap().folders(None).system,
        None
    );
    assert!(ModulesDir::of("--module", "/m").is_none());
    assert!(ModulesDir::is_word(FLAG_ONLY) && ModulesDir::is_word(FLAG_ADD));
    assert!(!ModulesDir::is_word("--bogus"));
}

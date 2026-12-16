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

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| (*w).to_owned()).collect()
}

#[test]
fn a_window_start_loses_the_two_words_and_keeps_the_others_in_order() {
    let dir = there("m");
    let dir = dir.to_str().unwrap();
    let (rest, got) = ModulesDir::strip(&words(&[
        "--description",
        "p",
        "--only-modules",
        dir,
        "--style",
        "x",
    ]))
    .unwrap();
    assert_eq!(rest, words(&["--description", "p", "--style", "x"]));
    assert_eq!(got, Some(ModulesDir::replacing(dir)));
    let (rest, got) = ModulesDir::strip(&words(&["--modules", dir])).unwrap();
    assert_eq!(rest, Vec::<String>::new());
    assert_eq!(got, Some(ModulesDir::adding(dir)));
    assert_eq!(
        ModulesDir::strip(&words(&["--description", "p"]))
            .unwrap()
            .1,
        None
    );
}

#[test]
fn a_second_choice_or_a_word_without_a_value_is_refused() {
    for list in [
        &["--modules", "a", "--only-modules", "b"][..],
        &["--modules", "a", "--modules", "b"][..],
        &["--description", "p", "--only-modules"][..],
    ] {
        assert!(ModulesDir::strip(&words(list)).is_err(), "{list:?}");
    }
}

//! The host hands the date packages to the window (K-W3, wave 23): `Sources::dates` of `StarterSources` is the folder below `SHARE_DIR`
//! (`dates/<tag>/names.blob`), not `NoDates`; without a package of the language the names stay neutral and the host says ONE line.
//! Pattern: Contract test of the port `Sources::dates` (Dependency Injection). Tests: example-based. Mutants: the override removed
//! (the port answers `NoDates`: test 1 and the real-names test in `dates_package.rs` red); the line said on every call (test 2 red);
//! the line never said (test 2 red); the language of the line not named (test 2 red).

mod support;
use support::install::no_system;

use std::cell::RefCell;
use std::fs;

use fs_components_mf2::date_names;
use fs_components_words::{Locale, Weekday, Width};
use fs_forms_run::Sources;
use fs_starter_host::sources::StarterSources;

fn locale(tag: &str) -> Locale {
    Locale::parse(tag).unwrap()
}

/// 1: the port answers the packages below the root: the bytes of `dates/de/names.blob` come back for `de`, none for a language
/// without a package (no ICU data needed: the bytes are only handed on, the reader is tested with real names in `dates_package.rs`).
#[test]
fn the_port_hands_out_the_packages_below_the_root() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("dates/de")).unwrap();
    fs::write(dir.path().join("dates/de/names.blob"), b"names-of-de").unwrap();
    let sources = StarterSources::in_places(&no_system()).with_dates_root(dir.path());
    let dates = Sources::dates(&sources);
    assert_eq!(
        dates.names(&locale("de")).as_deref(),
        Some(&b"names-of-de"[..])
    );
    assert!(dates.names(&locale("fr")).is_none(), "no package of fr");
}

/// 2: no package of the language: neutral names (`Mon`, ISO title) and ONE line, naming the language and the place; a second call
/// (even for another language) says nothing more; a package that is there says nothing.
#[test]
fn without_a_package_the_names_are_neutral_and_one_line_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let sources = StarterSources::in_places(&no_system()).with_dates_root(dir.path());
    let lines = RefCell::new(Vec::<String>::new());
    let say = |l: &str| lines.borrow_mut().push(l.to_owned());
    let de = date_names(&*sources.dates_for(&locale("de"), say), &locale("de"));
    let _ = sources.dates_for(&locale("en"), say);
    assert_eq!(de.weekday(Weekday::Monday, Width::Short), "Mon");
    let lines = lines.into_inner();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("fs-starter: dates package of de missing"));
    assert!(lines[0].contains("dates/de/names.blob"), "{}", lines[0]);

    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("dates/de")).unwrap();
    fs::write(dir.path().join("dates/de/names.blob"), b"x").unwrap();
    let there = StarterSources::in_places(&no_system()).with_dates_root(dir.path());
    let said = RefCell::new(0);
    let _ = there.dates_for(&locale("de-AT"), |_| *said.borrow_mut() += 1);
    assert_eq!(said.into_inner(), 0, "de-AT is served by the package de");
}

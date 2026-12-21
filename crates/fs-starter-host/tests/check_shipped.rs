//! `--check-shipped`: the starter checks the description its own package installs, with no path word and no window.
//!
//! Pattern: Fixture (an install with the shipped description placed where the package puts it) + Specification (exit 0 for a good one,
//! a refusal on stderr and exit 1 for a broken or missing one, a usage error for an extra word).

mod support;
use std::path::PathBuf;
use support::install::Install;

const PACKAGED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../packaging/forms/settings/S-F1-liste.toml"
);

/// Where the package puts the description, below the shared folder of the test system.
fn shipped_file(i: &Install) -> PathBuf {
    i.dir
        .path()
        .join("test-system")
        .join(fs_starter_host::settings_port::SETTINGS_DESCRIPTION)
}

fn place(i: &Install, text: &str) {
    let file = shipped_file(i);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn run(i: &Install, words: &[&str]) -> (Option<i32>, String, String) {
    let out = i.run(words, "light", &[]);
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn the_shipped_description_that_matches_exits_0() {
    let i = Install::new();
    place(&i, &std::fs::read_to_string(PACKAGED).unwrap());
    let (rc, said, err) = run(&i, &["--check-shipped"]);
    assert_eq!(rc, Some(0), "{said}\n{err}");
    assert!(said.contains("is there"), "{said}");
}

#[test]
fn a_broken_shipped_description_exits_1_and_says_why_on_stderr() {
    let i = Install::new();
    place(&i, "this is [not a description");
    let (rc, said, err) = run(&i, &["--check-shipped"]);
    assert_eq!(rc, Some(1), "{said}\n{err}");
    assert!(err.contains("fs-starter:"), "{err}");
    assert!(!said.contains("is there"), "{said}");
}

#[test]
fn a_missing_shipped_description_says_the_installation_is_incomplete() {
    let i = Install::new();
    let (rc, _, err) = run(&i, &["--check-shipped"]);
    assert_eq!(rc, Some(1), "{err}");
    assert!(err.contains("S-F1-liste.toml"), "{err}");
}

#[test]
fn another_word_is_a_usage_error_and_never_a_path_to_open() {
    let i = Install::new();
    place(&i, &std::fs::read_to_string(PACKAGED).unwrap());
    let (rc, said, err) = run(&i, &["--check-shipped", "/etc/hostname"]);
    assert_eq!(rc, Some(2), "{said}\n{err}");
}

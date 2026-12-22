//! `--list-refusals`: the folders the host refused, with their causes; the labels are text objects.
//!
//! Mutants: the line left out -> `a_refused_folder_is_listed_with_its_cause`; the none-line left out -> `no_refusal_says_so`.

mod support;
use support::sets::{capture, json, modules_dir};
use support::{host, text};

#[test]
fn a_refused_folder_is_listed_with_its_cause() {
    // the file of `zip` names another module: refused, with the module name in the cause
    let dir = modules_dir(&[
        ("capture", &capture()),
        ("zip", &json("other", &["other.task.create"])),
    ]);
    let out = host(
        &[
            "--list-refusals",
            "--only-modules",
            dir.path().to_str().unwrap(),
        ],
        "light",
    );
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let said = text(&out.stdout);
    assert!(said.contains("Refused module zip:"), "{said}");
    assert!(!said.contains("capture"), "{said}");
}

#[test]
fn no_refusal_says_so() {
    let dir = modules_dir(&[("capture", &capture())]);
    let out = host(
        &[
            "--list-refusals",
            "--only-modules",
            dir.path().to_str().unwrap(),
        ],
        "light",
    );
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(
        text(&out.stdout).contains("No module folder was refused"),
        "{}",
        text(&out.stdout)
    );
}

#[test]
fn another_word_is_a_usage_error() {
    let out = host(&["--list-refusals", "--bogus"], "light");
    assert_ne!(out.status.code(), Some(0));
}

//! `--check-system` and a module that is up but holds nothing yet (the catalog before its first source is read answers its form with
//! `not-ready` 503): that is yellow `module-empty`, never red; any other refusal of a first read stays red.
//!
//! Pattern: Fixture (the fake module refuses a form as `FAKE_REFUSE` says) + Specification (what the check counts as a fault).

mod support;
use support::install::{Install, Service};

const FORMS: &str = r#"[
 {"name":"rows","version":"1.0","type":"Member",
  "map":{"items":"Member","label":"person","columns":["role","level"]},
  "fields":{"person":"reference","role":"reference","level":"text"}}
]"#;

/// A fresh install: the module is up and its one form is refused as `refuse` says (`kind:status:detail`).
fn check(refuse: &str) -> (Option<i32>, String) {
    let i = Install::new();
    i.module("groups", "0.1.0", FORMS, &Service::Fake);
    let want = format!("rows={refuse}");
    let out = i.run(&["--check-system"], "light", &[("FAKE_REFUSE", &want)]);
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn a_first_read_that_is_not_ready_is_yellow_module_empty_with_the_doors_words() {
    let (rc, said) = check("not-ready:503:no catalog is read yet");
    assert_eq!(rc, Some(0), "{said}");
    assert!(
        said.contains(
            "yellow module-empty module=groups form=rows@1.0 source=0 kind=not-ready status=503 reason=\"no catalog is read yet\""
        ),
        "{said}"
    );
    assert!(said.contains("ok module-up module=groups"), "{said}");
    assert!(!said.contains("module-down"), "{said}");
}

#[test]
fn a_fresh_install_with_an_empty_module_has_no_red() {
    let (_, said) = check("not-ready:503:no catalog is read yet");
    assert!(said.contains("check-system-done red=0"), "{said}");
}

#[test]
fn any_other_refusal_of_a_first_read_stays_red_and_says_what_was_asked() {
    let (rc, said) = check("forbidden:403:not for you");
    assert_ne!(rc, Some(0), "{said}");
    assert!(
        said.contains("red module-down module=groups form-source-forbidden"),
        "{said}"
    );
    for part in [
        "form=rows@1.0",
        "source=0",
        "kind=forbidden",
        "status=403",
        "reason=not for you",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
    assert!(!said.contains("module-empty"), "{said}");
}

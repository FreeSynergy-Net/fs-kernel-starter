//! `--check-system` and a form of the kind `single-record`: its scope is always one record id, a module refuses any other with 404, so the
//! check does not read it and says it yellow (`single-record-not-probed`).

mod support;
use support::install::{Install, Service};

fn run(i: &Install) -> (Option<i32>, Vec<String>) {
    let out = i.run(&["--check-system"], "light", &[]);
    let lines = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_owned)
        .collect();
    (out.status.code(), lines)
}

fn has(lines: &[String], start: &str) -> bool {
    lines.iter().any(|l| l.starts_with(start))
}

/// The groups forms plus a one-record form of the type `Member`: the fake refuses it (404 `unknown-scope`) without a record id, like a module.
const WITH_SINGLE: &str = r#"[
 {"name":"rows","version":"1.0","type":"Member",
  "map":{"items":"Member","label":"person","columns":["role","level"]},
  "fields":{"person":"reference","role":"reference","level":"text"}},
 {"name":"single-record","version":"1.2","type":"Member",
  "map":{"item":"Member","label":"person"},
  "fields":{"person":"reference"}}
]"#;

#[test]
fn a_single_record_form_is_not_probed_it_is_yellow_never_red() {
    let i = Install::new();
    i.module("groups", "0.1.0", WITH_SINGLE, &Service::Fake);
    let (rc, lines) = run(&i);
    assert_eq!(rc, Some(0), "{lines:?}");
    assert!(has(&lines, "ok module-up module=groups"), "{lines:?}");
    assert!(
        has(&lines, "ok read module=groups form=rows records="),
        "{lines:?}"
    );
    assert!(
        lines.contains(
            &"yellow single-record-not-probed module=groups form=single-record@1.2".to_owned()
        ),
        "{lines:?}"
    );
    assert!(!has(&lines, "red "), "{lines:?}");
    assert!(
        !has(&lines, "ok read module=groups form=single-record"),
        "{lines:?}"
    );
}

/// The fake serves `rows` only in the scope `members` (404 `unknown-scope` without it), and the module declares no scope for it.
const ONLY_IN: (&str, &str) = ("FAKE_ONLY_SCOPE", "rows=members");

#[test]
fn a_scoped_form_without_a_declared_scope_is_skipped_yellow_not_module_down() {
    let i = Install::new();
    i.module("groups", "0.1.0", WITH_SINGLE, &Service::Fake);
    let out = i.run(&["--check-system"], "light", &[ONLY_IN]);
    let lines: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(out.status.code(), Some(0), "{lines:?}");
    assert!(has(&lines, "ok module-up module=groups"), "{lines:?}");
    assert!(
        lines.contains(&"yellow check-skipped scoped form module=groups form=rows@1.0".to_owned()),
        "{lines:?}"
    );
    assert!(!has(&lines, "red "), "{lines:?}");
}

#[test]
fn another_refusal_of_a_plain_form_stays_red() {
    let i = Install::new();
    i.module("groups", "0.1.0", WITH_SINGLE, &Service::Fake);
    let out = i.run(
        &["--check-system"],
        "light",
        &[("FAKE_REFUSE", "rows=broken:500:it is down")],
    );
    let lines: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(out.status.code(), Some(3), "{lines:?}");
    assert!(has(&lines, "red module-down module=groups"), "{lines:?}");
}

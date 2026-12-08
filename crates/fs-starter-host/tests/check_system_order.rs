//! `--check-system` starts the modules in the order of their `requires` (K6: `event` needs `person`, so `person` is started and read first,
//! although `event` comes first by name). Mutants: the order of the names (the first test), a cycle or a missing module counted as ok.

mod support;
use support::install::{GOOD_FORMS, Install, Service};

/// A module whose `commands.json` says `requires` (the field the modules write).
/// The fake service serves ONE name (`FAKE_MODULE`), so only the module `event` has a service in these tests; the others have none (`module-down`, a line in its place).
fn module(i: &Install, name: &str, requires: &str) {
    let service = if name == "event" {
        Service::Fake
    } else {
        Service::None
    };
    i.module(name, "0.1.0", GOOD_FORMS, &service);
    let file = i.folder(name).join("catalog").join("commands.json");
    let text = std::fs::read_to_string(&file).unwrap();
    let with = text.replacen(
        "\"commands\"",
        &format!("\"requires\":{requires},\"commands\""),
        1,
    );
    std::fs::write(file, with).unwrap();
}

fn run(i: &Install) -> (Option<i32>, Vec<String>) {
    let out = i.run(&["--check-system"], "light", &[("FAKE_MODULE", "event")]);
    let lines = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_owned)
        .collect();
    (out.status.code(), lines)
}

fn at(lines: &[String], start: &str) -> usize {
    lines
        .iter()
        .position(|l| l.starts_with(start))
        .unwrap_or_else(|| panic!("{start}: {lines:?}"))
}

#[test]
fn a_module_is_started_after_the_module_it_requires_not_in_the_order_of_the_names() {
    let i = Install::new();
    module(
        &i,
        "event",
        r#"[{"module":"person","required":true,"at_least":"0.1.0"}]"#,
    );
    module(&i, "person", "[]");
    let (rc, lines) = run(&i);
    // person has no service here: it is red, but its line comes first
    assert_eq!(rc, Some(3), "{lines:?}");
    assert!(
        at(&lines, "red module-down module=person") < at(&lines, "ok module-up module=event"),
        "{lines:?}"
    );
}

#[test]
fn a_cycle_is_red_with_the_modules_named() {
    let i = Install::new();
    module(&i, "event", r#"[{"module":"person"}]"#);
    module(&i, "person", r#"[{"module":"event"}]"#);
    let (rc, lines) = run(&i);
    assert_eq!(rc, Some(3), "{lines:?}");
    assert!(
        lines.contains(&"red module-requires-cycle modules=\"event,person\"".to_owned()),
        "{lines:?}"
    );
}

#[test]
fn a_required_module_that_is_not_installed_is_red_and_the_module_is_still_tried() {
    let i = Install::new();
    module(&i, "event", r#"[{"module":"person","required":true}]"#);
    let (rc, lines) = run(&i);
    assert_eq!(rc, Some(3), "{lines:?}");
    assert!(
        lines.contains(
            &"red module-requires-missing module=event needs=person required=true".to_owned()
        ),
        "{lines:?}"
    );
    at(&lines, "ok module-up module=event");
}

#[test]
fn an_optional_module_that_is_not_installed_is_only_yellow() {
    let i = Install::new();
    module(&i, "event", r#"[{"module":"person","required":false}]"#);
    let (rc, lines) = run(&i);
    assert_eq!(rc, Some(0), "{lines:?}");
    assert!(
        lines.contains(
            &"yellow module-requires-missing module=event needs=person required=false".to_owned()
        ),
        "{lines:?}"
    );
}

#[test]
fn an_installed_module_that_is_too_old_is_never_said_as_missing() {
    for (required, colour) in [(true, "red"), (false, "yellow")] {
        let i = Install::new();
        module(
            &i,
            "event",
            &format!(r#"[{{"module":"person","required":{required}}}]"#),
        );
        module(&i, "person", "[]");
        let file = i.folder("person").join("catalog").join("commands.json");
        let text = std::fs::read_to_string(&file).unwrap();
        std::fs::write(
            file,
            text.replacen("\"contract_version\":\"0.1.0\",", "", 1),
        )
        .unwrap();
        let (_, lines) = run(&i);
        let want = format!(
            "{colour} module-requires-too-old module=event needs=person required={required} package=fs-module-person action=update"
        );
        assert!(lines.contains(&want), "{lines:?}");
        assert!(
            !lines.iter().any(|l| l.contains("module-requires-missing")),
            "{lines:?}"
        );
    }
}

//! A program whose link plan this build cannot follow does not start: no window and no picture, no service, and the exit code is the
//! contract code (3), the one `--picture` names for a host error.
//!
//! Mutant: `plan_gate::run` answering `Ok` always = red (exit 0, the picture is written).

mod support;
use support::install::{GOOD_FORMS, Install, Service, groups};
use support::text;

#[test]
fn a_refused_link_plan_opens_nothing_and_ends_with_the_contract_code() {
    let i = Install::new();
    i.module("groups", "0.1.0", GOOD_FORMS, &Service::Fake);
    let package = tempfile::tempdir().unwrap();
    std::fs::create_dir(package.path().join("forms")).unwrap();
    std::fs::copy(groups(), package.path().join("forms/groups.toml")).unwrap();
    // this build has no way `linked`
    let manifest = r#"schema = 2
[program]
"fs:link" = "*=linked"
name = "groups"
version = "0.0.1"
skeleton = "0.1.0"
[[frontend]]
standard = "groups"
layout = "forms/groups.toml"
[[module]]
name = "groups"
kind = "standard"
version = "0.1.0"
"#;
    std::fs::write(package.path().join("scaffold.toml"), manifest).unwrap();
    let picture = package.path().join("w.png");
    let (program, png) = (
        package.path().to_str().unwrap(),
        picture.to_str().unwrap().to_owned(),
    );
    let out = i.run(&["--description", program, "--picture", &png], "light", &[]);
    let said = text(&out.stderr);
    assert!(said.contains("no-link-way"), "{said}");
    assert_eq!(out.status.code(), Some(3), "{said}");
    assert!(!picture.exists(), "a window was drawn: {said}");
    assert!(!i.started("groups"), "{said}");
}

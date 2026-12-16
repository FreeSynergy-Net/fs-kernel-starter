//! `--check-system` and a list form that is served only in a scope of its own (event: the calendars): the check takes the scope from what
//! the module declares in `commands.json` (`context`), never from a word of the host; a window takes it from the source of its description.

mod support;
use support::install::{Install, Service, commands, groups};
use support::{skip_or_fail, text};

const FORMS: &str = r#"[
 {"name":"tree","version":"1.0","type":"Group",
  "map":{"nodes":"Group","parent":"parent","label":"name","edge-kind":"mode","owner-mark":"mine"},
  "fields":{"parent":"reference","name":"text","mode":"choice","mine":"bool"}},
 {"name":"rows","version":"1.0","type":"Member",
  "map":{"items":"Member","label":"person","columns":["role","level"]},
  "fields":{"person":"reference","role":"reference","level":"text"}}
]"#;

/// The fake serves `rows` only in the scope `members`, as a real module does with the scope of its own.
const ONLY_IN: (&str, &str) = ("FAKE_ONLY_SCOPE", "rows=members");

/// The set of the module with one parameter filled from the scope `context`.
fn declare(i: &Install, context: &str) {
    let set = commands("groups", "0.1.0").replace(
        r#""access":"write","#,
        &format!(
            r#""access":"write","params":[{{"path":"member","type":"text","context":"{context}"}}],"#
        ),
    );
    std::fs::write(i.folder("groups").join("catalog/commands.json"), set).unwrap();
}

fn check(i: &Install) -> (Option<i32>, String) {
    let out = i.run(&["--check-system"], "light", &[ONLY_IN]);
    (out.status.code(), text(&out.stdout))
}

#[test]
fn the_check_reads_a_scoped_form_in_the_scope_the_module_declares() {
    let i = Install::new();
    i.module("groups", "0.1.0", FORMS, &Service::Fake);
    declare(&i, "members");
    let (rc, said) = check(&i);
    assert_eq!(rc, Some(0), "{said}");
    assert!(
        said.contains("ok read module=groups form=rows records="),
        "{said}"
    );
    assert!(
        said.contains("ok read module=groups form=tree records="),
        "{said}"
    );
}

#[test]
fn a_scope_the_module_does_not_declare_is_skipped_yellow_not_red() {
    let i = Install::new();
    i.module("groups", "0.1.0", FORMS, &Service::Fake);
    declare(&i, "elsewhere-gone");
    // the fake refuses every other scope of `rows`
    let (rc, said) = check(&i);
    // the module answered (its 404 is the correct word): alive, the form is named and left out
    assert_eq!(rc, Some(0), "{said}");
    assert!(
        said.contains("yellow check-skipped scoped form module=groups form=rows@1.0"),
        "{said}"
    );
    assert!(!said.contains("red "), "{said}");
}

#[test]
fn a_window_reads_in_the_scope_its_description_names() {
    let i = Install::new();
    i.module("groups", "0.1.0", FORMS, &Service::Fake);
    let own = tempfile::tempdir().unwrap();
    let description = own.path().join("groups.toml");
    let written = std::fs::read_to_string(groups()).unwrap().replace(
        "type = \"Member\"\nscope = \"all\"",
        "type = \"Member\"\nscope = \"members\"",
    );
    std::fs::write(&description, written).unwrap();
    let picture = own.path().join("w.png");
    let out = i.run(
        &[
            "--description",
            description.to_str().unwrap(),
            "--picture",
            picture.to_str().unwrap(),
        ],
        "light",
        &[ONLY_IN],
    );
    let said = text(&out.stderr);
    if out.status.code() != Some(0) {
        skip_or_fail(&said);
        return;
    }
    assert!(
        said.contains("read form=rows source=2 scope=members records="),
        "{said}"
    );
}

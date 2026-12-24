//! `fs-starter <package-path>`: the data package written by `fs-blueprint new` is the argument; the host reads its facts, names the
//! pending parts and hands the layout to `fs-forms-run`. No window is opened here (`--check`); the headless proof is the exit code
//! and the lines. Tests: example-based. Mutants: the package line left out; a broken scaffold.toml opened anyway.

mod support;
use support::{forms_package, host, text};

use fs_starter::Exit;

#[test]
fn the_package_is_read_and_named_before_the_layout_is_fetched() {
    let out = host(&[&forms_package(), "--check"], "light");
    let err = text(&out.stderr);
    assert!(
        err.contains("package forms (skeleton 0.1.0), frontends simple (standard: simple, layout forms/simple.toml)"),
        "{err}"
    );
    assert_eq!(err.matches("skeleton-part-pending").count(), 1, "{err}");
}

#[test]
fn the_valid_seed_layout_of_the_generator_is_accepted() {
    // `fs-blueprint new` seeds a real, readable forms layout (schema 1, kind frontend): `--check` succeeds.
    let out = host(&[&forms_package(), "--check"], "light");
    let err = text(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{err}");
    assert!(!err.contains("layout-"), "no layout error: {err}");
}

/// A copy of the fixture in a temp folder whose `forms/simple.toml` is `layout`.
fn package_with_layout(layout: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let from = std::path::PathBuf::from(forms_package());
    std::fs::copy(from.join("scaffold.toml"), dir.path().join("scaffold.toml")).unwrap();
    std::fs::create_dir(dir.path().join("forms")).unwrap();
    std::fs::write(dir.path().join("forms/simple.toml"), layout).unwrap();
    dir
}

#[test]
fn a_layout_that_is_only_a_placeholder_comment_is_said_and_never_an_empty_window() {
    // The old generated forms/simple.toml was only a comment: fs-forms-run refuses it with a code; the host exits with a failure
    // code instead of showing nothing.
    let dir = package_with_layout("# the forms description of fs-forms (placeholder)\n");
    let out = host(&[dir.path().to_str().unwrap(), "--check"], "light");
    let err = text(&out.stderr);
    assert_ne!(out.status.code(), Some(0), "{err}");
    assert!(err.contains("layout-"), "a coded cause is named: {err}");
}

#[test]
#[ignore = "needs FS_BLUEPRINT_BIN (a built fs-blueprint of fs-release main dcbf81b or newer)"]
fn what_fs_blueprint_new_writes_is_accepted_by_the_host() {
    // The chain: scaffold.toml -> `fs-blueprint new` -> data package -> `fs-starter <package> --check`. Needs the built generator;
    // its path comes in `FS_BLUEPRINT_BIN`. The test is `#[ignore]`d, so the skip shows in every run; `cargo test -- --ignored`
    // runs it, and then a missing `FS_BLUEPRINT_BIN` is a failure.
    let bin =
        std::env::var_os("FS_BLUEPRINT_BIN").expect("FS_BLUEPRINT_BIN names a built fs-blueprint");
    let work = tempfile::tempdir().unwrap();
    let from = std::path::PathBuf::from(forms_package());
    std::fs::copy(
        from.join("scaffold.toml"),
        work.path().join("scaffold.toml"),
    )
    .unwrap();
    let made = work.path().join("made");
    let generated = std::process::Command::new(bin)
        .current_dir(work.path())
        .args(["new", "scaffold.toml", "--out"])
        .arg(&made)
        .output()
        .unwrap();
    assert_eq!(
        generated.status.code(),
        Some(0),
        "{}",
        text(&generated.stderr)
    );
    let out = host(&[made.to_str().unwrap(), "--check"], "light");
    let err = text(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{err}");
    assert!(err.contains("package forms (skeleton 0.1.0)"), "{err}");
}

#[test]
fn a_scaffold_that_is_not_toml_ends_with_a_failure_and_is_not_opened() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("scaffold.toml"), "[program\n").unwrap();
    let out = host(&[dir.path().to_str().unwrap(), "--check"], "light");
    assert_eq!(
        out.status.code(),
        Some(i32::from(Exit::FAILED.code())),
        "{}",
        text(&out.stderr)
    );
    assert!(text(&out.stderr).contains("package-unreadable"));
}

#[test]
fn the_reader_gives_the_three_facts() {
    let p = fs_starter_host::read_package(std::path::Path::new(&forms_package()))
        .unwrap()
        .unwrap();
    assert_eq!(p.program, "forms");
    assert_eq!(p.skeleton, "0.1.0");
    assert_eq!(p.frontends.len(), 1);
    assert_eq!(p.frontends[0].id, "simple");
    assert_eq!(p.frontends[0].layout.as_deref(), Some("forms/simple.toml"));
    assert_eq!(p.frontends[0].covers, ["all"]);
    assert!(
        fs_starter_host::read_package(std::path::Path::new("/no/such"))
            .unwrap()
            .is_none()
    );
}

fn two() -> String {
    format!(
        "{}/../../tests/data/two-frontends",
        env!("CARGO_MANIFEST_DIR")
    )
}

#[test]
fn a_package_with_two_frontends_opens_the_first_of_its_list_and_names_both() {
    // no `--frontend`: the first `[[frontend]]` of the file is the one that opens (not "the only file", not an error)
    let out = host(&[&two(), "--check"], "light");
    let err = text(&out.stderr);
    assert!(
        err.contains("frontends classic, board (standard: classic, layout forms/list.toml)"),
        "{err}"
    );
    assert_eq!(out.status.code(), Some(0), "{err}");
    assert!(
        text(&out.stdout).contains("the frontend classic is there"),
        "{}",
        text(&out.stdout)
    );
    // a named one wins over the list
    let out = host(&[&two(), "--check", "--frontend", "board"], "light");
    assert!(
        text(&out.stdout).contains("the frontend board is there"),
        "{}",
        text(&out.stdout)
    );
}

fn package_with(scaffold: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("scaffold.toml"), scaffold).unwrap();
    dir
}

#[test]
fn the_old_table_frontend_is_a_list_of_one() {
    // fs-tasks main still writes `[frontend]`; the host must say the same frontend that fs-forms-run opens (mutant: table ignored)
    let dir = package_with(
        "[program]\nname = \"x\"\n[frontend]\nstandard = \"a\"\nlayout = \"forms/a.toml\"\ncovers = \"all\"\n",
    );
    let p = fs_starter_host::read_package(dir.path()).unwrap().unwrap();
    assert_eq!(p.frontends.len(), 1);
    assert_eq!(p.frontends[0].id, "a");
    assert_eq!(p.frontends[0].layout.as_deref(), Some("forms/a.toml"));
    assert!(
        fs_starter_host::package_line(&p)
            .contains("frontends a (standard: a, layout forms/a.toml)"),
        "{}",
        fs_starter_host::package_line(&p)
    );
}

#[test]
fn table_and_array_frontend_in_one_file_is_a_coded_refusal() {
    let dir = package_with(
        "[program]\nname = \"x\"\n[frontend]\nstandard = \"a\"\n[[frontend]]\nstandard = \"b\"\n",
    );
    let e = fs_starter_host::read_package(dir.path()).unwrap_err();
    assert!(e.contains("frontend-both-forms"), "{e}");
}

#[test]
fn a_covers_of_another_type_is_a_coded_refusal() {
    let dir = package_with("[program]\nname = \"x\"\n[[frontend]]\nstandard = \"a\"\ncovers = 3\n");
    let e = fs_starter_host::read_package(dir.path()).unwrap_err();
    assert!(e.contains("frontend-covers-type"), "{e}");
}

#[test]
fn a_frontend_without_standard_is_a_coded_refusal() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("scaffold.toml"),
        "[program]\nname = \"x\"\n[[frontend]]\nlayout = \"forms/a.toml\"\n",
    )
    .unwrap();
    let e = fs_starter_host::read_package(dir.path()).unwrap_err();
    assert!(e.contains("frontend-standard-missing"), "{e}");
}

#[test]
fn the_link_plan_of_the_manifest_is_read_and_a_broken_one_refuses_the_package() {
    let dir = package_with("[program]\nname = \"x\"\n\"fs:link\" = \"*=linked,process\"\n");
    let p = fs_starter_host::read_package(dir.path()).unwrap().unwrap();
    assert_eq!(p.link.to_text(), "*=linked,process");
    let dir = package_with("[program]\nname = \"x\"\n");
    let p = fs_starter_host::read_package(dir.path()).unwrap().unwrap();
    assert_eq!(p.link.to_text(), "*=process");
    for broken in ["\"person\"", "3"] {
        let dir = package_with(&format!(
            "[program]\nname = \"x\"\n\"fs:link\" = {broken}\n"
        ));
        let line = fs_starter_host::read_package(dir.path()).unwrap_err();
        assert!(
            line.starts_with("package-unreadable: ") && line.contains("link plan"),
            "{line}"
        );
    }
}

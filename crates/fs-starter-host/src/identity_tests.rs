//! Rows of [`super::of`] over made-up system places.
//!
//! Pattern: Table-driven test.

use super::*;
use std::os::unix::fs::{MetadataExt, PermissionsExt};

fn places() -> (tempfile::TempDir, SystemPlaces) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("programs/tasks")).unwrap();
    let owner = std::fs::metadata(dir.path()).unwrap().uid();
    let places = SystemPlaces::for_test(vec![dir.path().to_path_buf()], owner);
    (dir, places)
}

fn mine(name: &str) -> Identity {
    Identity::Local(name.to_owned())
}

#[test]
fn the_system_folder_is_the_identity_and_its_file_must_agree() {
    let (dir, p) = places();
    let folder = dir.path().join("programs/tasks");
    assert_eq!(of(&folder, "tasks", &p), Ok(installed("tasks")));
    assert_eq!(of(&folder.join(""), "tasks", &p), Ok(installed("tasks")));
    for field in ["people", "Tasks", ""] {
        let e = of(&folder, field, &p).unwrap_err();
        assert!(e.starts_with(NAME_DIFFERS), "{e}");
    }
}

#[test]
fn any_other_folder_never_borrows_an_installed_name() {
    let (dir, p) = places();
    let borrowed = Ok(Identity::Borrowed("tasks".to_owned()));
    for path in [
        Path::new("/somewhere/tasks").to_path_buf(),
        Path::new("tasks").to_path_buf(),
        dir.path().join("programs/tasks/inner"),
        dir.path().join("programs/../programs/tasks"),
    ] {
        assert_eq!(of(&path, "tasks", &p), borrowed, "{path:?}");
        assert_eq!(of(&path, "mytool", &p), Ok(mine("mytool")), "{path:?}");
    }
}

#[test]
fn a_system_folder_that_does_not_pass_the_check_gives_no_identity() {
    let (dir, p) = places();
    let folder = dir.path().join("programs/tasks");
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o777)).unwrap();
    assert_eq!(
        of(&folder, "tasks", &p),
        Ok(Identity::Borrowed("tasks".to_owned()))
    );
}

fn installed(name: &str) -> Identity {
    Identity::Installed(name.to_owned())
}

/// Card S1 (review G-3, D2-a): the short name is asked, so the binary's prefix borrows too; what is no name gets none.
#[test]
fn the_prefixed_name_borrows_like_the_short_one_and_a_bad_name_is_none() {
    let (_dir, p) = places();
    let loose = Path::new("/somewhere/x");
    let borrowed = || Ok(Identity::Borrowed("tasks".to_owned()));
    assert_eq!(of(loose, "tasks", &p), borrowed());
    assert_eq!(of(loose, "fs-tasks", &p), borrowed());
    for bad in ["fs-fs-tasks", "Tasks", "FS-TASKS", "ta sks", "../tasks", ""] {
        assert_eq!(of(loose, bad, &p), Ok(Identity::Nameless), "{bad:?}");
    }
    // not installed: a developer's own name, never `Installed`
    assert_eq!(of(loose, "fs-mytool", &p), Ok(mine("fs-mytool")));
}

#[test]
fn only_the_installed_program_attests_a_program() {
    let attests = |i: &Identity| i.attested();
    let program = attests(&installed("tasks")).expect("installed attests");
    assert_eq!(
        program,
        Attested::Program(AttestedProgram::of_installed("tasks").unwrap())
    );
    assert_eq!(
        attests(&installed("fs-tasks")),
        attests(&installed("tasks")),
        "one program, one name"
    );
    for other in [
        mine("tasks"),
        Identity::Borrowed("tasks".to_owned()),
        Identity::Nameless,
    ] {
        assert_eq!(attests(&other), None, "{other:?}");
    }
}

/// The window is told `Attested::Program` for the installed program only; every other kind tells nothing.
#[test]
fn only_the_installed_program_tells_the_window_a_program() {
    let told = |i: &Identity| {
        let mut said = Vec::new();
        i.tell_window(|a| said.push(a));
        said
    };
    assert_eq!(
        told(&installed("tasks")),
        vec![Attested::Program(
            AttestedProgram::of_installed("tasks").unwrap()
        )]
    );
    for other in [
        mine("tasks"),
        Identity::Borrowed("tasks".to_owned()),
        Identity::Nameless,
    ] {
        assert!(told(&other).is_empty(), "{other:?}");
    }
}

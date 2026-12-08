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
    Identity::Program(name.to_owned())
}

#[test]
fn the_system_folder_is_the_identity_and_its_file_must_agree() {
    let (dir, p) = places();
    let folder = dir.path().join("programs/tasks");
    assert_eq!(of(&folder, "tasks", &p), Ok(mine("tasks")));
    assert_eq!(of(&folder.join(""), "tasks", &p), Ok(mine("tasks")));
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

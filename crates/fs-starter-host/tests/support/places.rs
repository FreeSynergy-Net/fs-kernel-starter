//! The places of the system a settings test reads: none, or an empty temporary tree (per OS).

#[cfg(unix)]
use std::fs;

use fs_starter::SystemPlaces;

/// No system place at all (only the scaffold's own file is read).
#[cfg(unix)]
pub fn no_places() -> SystemPlaces {
    SystemPlaces::for_test(vec![], 0)
}
#[cfg(windows)]
pub fn no_places() -> SystemPlaces {
    SystemPlaces::for_test_as_user(vec![])
}

/// A temp folder as the one system place (owned by the user who runs the test), and the places that trust it.
#[cfg(unix)]
pub fn places() -> (tempfile::TempDir, SystemPlaces) {
    use std::os::unix::fs::MetadataExt;
    let top = tempfile::tempdir().unwrap();
    let owner = fs::metadata(top.path()).unwrap().uid();
    let places = SystemPlaces::for_test(vec![top.path().to_path_buf()], owner);
    (top, places)
}
#[cfg(windows)]
pub fn places() -> (tempfile::TempDir, SystemPlaces) {
    // a folder only Administrators may touch (as `system_windows.rs` of fs-starter does): a plain temp folder is writable by others
    let top = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let out = std::process::Command::new("icacls")
        .arg(top.path())
        .args(["/inheritance:r", "/grant:r", "*S-1-5-32-544:(OI)(CI)F"])
        .output()
        .expect("icacls runs");
    assert!(out.status.success(), "icacls: {out:?}");
    let places = SystemPlaces::for_test_as_user(vec![top.path().to_path_buf()]);
    (top, places)
}

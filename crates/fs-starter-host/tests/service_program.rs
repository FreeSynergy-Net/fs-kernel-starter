//! Where the settings service program is looked for (review SHOULD-1): only absolute folders, so a file in the current folder is
//! never found, also where the system has no folder of programs (Windows). One test in a file of its own: it changes the current
//! folder of its process.
//!
//! Pattern: Characterization test.

use std::path::Path;

use fs_starter_host::open_setting::{service_program, system_bin};

#[test]
fn a_file_in_the_current_folder_is_not_found() {
    let file = format!("fs-settings{}", std::env::consts::EXE_SUFFIX);
    let here = tempfile::tempdir().expect("dir");
    let beside = tempfile::tempdir().expect("dir");
    std::fs::write(here.path().join(&file), "planted").expect("file");
    std::env::set_current_dir(here.path()).expect("current folder");
    let running = beside.path().join("fs-starter");
    for system in [None, Some(Path::new("")), Some(Path::new("."))] {
        assert_eq!(service_program(&running, system), None, "{system:?}");
        assert_eq!(
            service_program(Path::new("fs-starter"), system),
            None,
            "{system:?}"
        );
    }
    // an absolute folder is asked as before
    assert_eq!(
        service_program(&running, Some(here.path())),
        Some(here.path().join(&file))
    );
    std::fs::write(beside.path().join(&file), "beside").expect("file");
    assert_eq!(
        service_program(&running, None),
        Some(beside.path().join(&file))
    );
    assert!(system_bin().is_none_or(Path::is_absolute));
    // leave the folder before it is removed (Windows)
    std::env::set_current_dir(beside.path().parent().expect("parent")).expect("current folder");
}

//! The call name and the words made of it (`invoked_as.rs`).
//!
//! Pattern: none - tests.

use super::*;

fn name_of(called: &str) -> Option<String> {
    program_of(OsStr::new(called)).map(|n| n.as_str().to_owned())
}

#[test]
fn fs_name_stands_for_the_program_name_wherever_the_link_lies() {
    for called in ["fs-tasks", "/usr/bin/fs-tasks", "./fs-tasks"] {
        assert_eq!(name_of(called).as_deref(), Some("tasks"), "{called}");
    }
    assert_eq!(name_of("fs-forms-run").as_deref(), Some("forms-run"));
    let with_suffix = format!("fs-tasks{}", std::env::consts::EXE_SUFFIX);
    assert_eq!(name_of(&with_suffix).as_deref(), Some("tasks"));
}

#[test]
fn the_host_itself_and_odd_names_stand_for_no_program() {
    for called in [
        "",
        "/",
        "..",
        "fs-starter",
        "/usr/bin/fs-starter",
        "fs-",
        "fs--x",
        "fs-fs-tasks",
        "fs-Tasks",
        "fs-a_b",
        "fs-tasks.old",
        "fs-tasks-",
        "-fs-tasks",
        "xfs-tasks",
        "tasks",
        "FS-tasks",
        "fs-tasks/..",
    ] {
        assert_eq!(name_of(called), None, "{called}");
    }
}

#[cfg(windows)]
#[test]
fn windows_takes_the_ending_in_any_case_and_a_backslash_path() {
    assert_eq!(name_of(r"C:\x\fs-tasks.EXE").as_deref(), Some("tasks"));
    assert_eq!(name_of("fs-starter.exe"), None);
}

#[cfg(unix)]
mod with_places {
    use super::*;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    fn w(words: &[&str]) -> Vec<String> {
        words.iter().map(|s| (*s).to_owned()).collect()
    }

    fn places() -> (tempfile::TempDir, SystemPlaces) {
        let dir = tempfile::tempdir().unwrap();
        for name in ["tasks", "starter"] {
            std::fs::create_dir_all(dir.path().join("programs").join(name)).unwrap();
        }
        let owner = std::fs::metadata(dir.path()).unwrap().uid();
        let places = SystemPlaces::for_test(vec![dir.path().to_path_buf()], owner);
        (dir, places)
    }

    fn run(called: &str, args: &[&str], places: &SystemPlaces) -> Result<Vec<String>, String> {
        words(OsStr::new(called), &w(args), places)
    }

    #[test]
    fn the_call_name_is_the_same_as_program_name() {
        let (_dir, p) = places();
        assert_eq!(
            run("/usr/bin/fs-tasks", &["--sample-data"], &p).unwrap(),
            w(&["--program", "tasks", "--sample-data"])
        );
        let ours = run("fs-tasks", &[], &p).unwrap();
        assert_eq!(
            crate::program_arg::with_program(&ours, &p).unwrap(),
            crate::program_arg::with_program(&w(&["--program", "tasks"]), &p).unwrap()
        );
    }

    #[test]
    fn the_host_name_odd_names_and_names_without_a_package_change_nothing() {
        let (_dir, p) = places();
        let args = ["--program", "groups", "--sample-data"];
        for called in [
            "fs-starter",
            "fs-forms-run",
            "fs-settings",
            "fs-nope",
            "fs-../tasks.x",
            "tasks",
            "",
        ] {
            assert_eq!(run(called, &args, &p).unwrap(), w(&args), "{called}");
            assert_eq!(run(called, &[], &p).unwrap(), w(&[]), "{called}");
        }
    }

    #[test]
    fn the_folder_of_the_call_name_is_never_used() {
        let (dir, p) = places();
        let elsewhere = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(elsewhere.path().join("programs/evil")).unwrap();
        let called = elsewhere.path().join("programs/evil/fs-tasks");
        let got = words(called.as_os_str(), &[], &p).unwrap();
        let got = crate::program_arg::with_program(&got, &p).unwrap();
        let trusted = dir.path().join("programs/tasks");
        assert_eq!(got, w(&["--description", trusted.to_str().unwrap()]));
        let evil = elsewhere.path().join("fs-evil");
        assert_eq!(words(evil.as_os_str(), &[], &p).unwrap(), w(&[]));
    }

    #[test]
    fn another_program_word_is_refused_and_the_same_one_is_not_doubled() {
        let (_dir, p) = places();
        for args in [
            &["--program", "groups"][..],
            &["--program", "tasks", "--program", "groups"][..],
        ] {
            let e = run("fs-tasks", args, &p).unwrap_err();
            assert!(e.starts_with("program-name-conflict:"), "{e}");
        }
        let same = ["--sample-data", "--program", "tasks"];
        assert_eq!(run("fs-tasks", &same, &p).unwrap(), w(&same));
        // no value: `--program` itself says that the name is missing
        assert_eq!(
            run("fs-tasks", &["--program"], &p).unwrap(),
            w(&["--program"])
        );
    }

    /// What the host makes of the words after the call name, up to the one reader of them.
    fn read(args: &[&str], p: &SystemPlaces) -> Result<(), String> {
        let words = run("fs-tasks", args, p)?;
        let words = crate::program_arg::with_bare_word(&words, p)?;
        let words = crate::program_arg::with_program(&words, p)?;
        fs_forms_run::parse(&words).map(|_| ())
    }

    #[test]
    fn a_path_next_to_the_call_name_is_refused_like_a_second_description() {
        let (_dir, p) = places();
        for path in ["/some/path", "./x", "starter"] {
            assert_eq!(
                read(&[path], &p).unwrap_err(),
                format!("unknown option {path}")
            );
        }
        assert_eq!(
            read(&["--description", "/some/path"], &p).unwrap_err(),
            "program-package-and-description"
        );
        assert_eq!(read(&[], &p), Ok(()));
    }

    #[test]
    fn program_with_an_equals_sign_is_no_word_of_the_host() {
        let (_dir, p) = places();
        for word in ["--program=starter", "--program=tasks"] {
            let refused = format!("unknown option {word}");
            assert_eq!(read(&[word], &p).unwrap_err(), refused);
            let alone = [word.to_owned()];
            let alone = crate::program_arg::with_program(&alone, &p).unwrap();
            assert_eq!(fs_forms_run::parse(&alone).unwrap_err(), refused);
        }
    }

    #[test]
    fn the_commands_of_the_host_are_left_alone() {
        let (_dir, p) = places();
        for args in [
            &["mcp", "--as", "x"][..],
            &["--check-system", "--program", "groups"][..],
            &["--list-commands"][..],
        ] {
            assert_eq!(run("fs-tasks", args, &p).unwrap(), w(args));
        }
    }

    #[test]
    fn a_place_that_does_not_pass_still_leaves_a_name_without_a_package_alone() {
        let (dir, p) = places();
        let programs = dir.path().join("programs");
        std::fs::set_permissions(&programs, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert_eq!(
            run("fs-nope", &["--version"], &p).unwrap(),
            w(&["--version"])
        );
    }

    #[test]
    fn a_package_that_does_not_pass_is_refused_by_program_not_skipped() {
        let (dir, p) = places();
        let folder = dir.path().join("programs/tasks");
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o777)).unwrap();
        let got = run("fs-tasks", &[], &p).unwrap();
        let e = crate::program_arg::with_program(&got, &p).unwrap_err();
        assert!(e.contains("writable"), "{e}");
    }
}

//! `--modules DIR` / `--only-modules DIR` on a window start: the words are checked before anything starts. A folder goes with a window of
//! real data only; with `--sample-data` (which attaches no module), with a second choice, without a value or on another command it is
//! a usage error (exit 2) and nothing is started. That a window attaches exactly the modules of DIR is proved at the source of the
//! window (`host_sources` tests of the crate); this file proves the words at the door of the binary.
//!
//! Pattern: none - tests of the exit codes of the host binary.

mod support;
use support::{host, tasks, text};

use fs_starter::Exit;

fn usage(args: &[&str]) -> String {
    let out = host(args, "light");
    let err = text(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(i32::from(Exit::USAGE.code())),
        "{args:?}: {err}"
    );
    assert_eq!(text(&out.stdout), "", "{args:?}");
    err
}

fn dir() -> String {
    std::env::temp_dir()
        .join("fs-no-such-modules")
        .to_string_lossy()
        .into_owned()
}

#[test]
fn sample_data_attaches_no_module_so_a_folder_with_it_is_a_usage_error() {
    let (tasks, dir) = (tasks(), dir());
    for flag in ["--modules", "--only-modules"] {
        let err = usage(&["--description", &tasks, "--sample-data", flag, &dir]);
        assert!(err.contains("modules-dir-window-only"), "{err}");
    }
}

#[test]
fn only_one_folder_choice_is_said_and_it_has_a_value() {
    let (tasks, dir) = (tasks(), dir());
    usage(&[
        "--description",
        &tasks,
        "--modules",
        &dir,
        "--only-modules",
        &dir,
    ]);
    usage(&[
        "--description",
        &tasks,
        "--only-modules",
        &dir,
        "--only-modules",
        &dir,
    ]);
    usage(&["--description", &tasks, "--modules"]);
}

#[test]
fn a_folder_goes_with_a_window_and_no_other_command() {
    let (tasks, dir) = (tasks(), dir());
    usage(&["--version", "--modules", &dir]);
    usage(&["--description", &tasks, "--check", "--only-modules", &dir]);
}

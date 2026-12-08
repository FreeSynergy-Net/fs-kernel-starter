//! A program's identity is the folder name of the system place, never the field `[program] name` of a description (review
//! MUST-1). Every run has its own installation (test system places next to a copy of the test host) and its own runtime folder.
//! The windows are `--picture` starts: they ask the window place of their identity and nothing else is started.
//!
//! Test list: a a system folder whose file names another program is refused; b a loose folder that names an installed program
//! takes no identity; c the installed one and d a name that is not installed hand over as before; e `--check-system` says a.
//!
//! Pattern: Characterization test (one made-up installation, the same words, one row per case).
#![cfg(unix)]

mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Output;
use std::time::Duration;

use fs_starter_host::instance::{Claim, Guard, InstanceTimes, claim};
use support::install::Install;

/// A data package at `folder` whose file calls itself `field` (a copy of the tasks package, the name changed).
fn package(folder: &PathBuf, field: &str) {
    copy(&PathBuf::from(support::tasks()), folder);
    let file = folder.join("scaffold.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    let new = text.replacen("name = \"tasks\"", &format!("name = \"{field}\""), 1);
    std::fs::write(file, new).unwrap();
}

fn copy(from: &PathBuf, to: &PathBuf) {
    std::fs::create_dir_all(to).unwrap();
    std::fs::set_permissions(to, std::fs::Permissions::from_mode(0o755)).unwrap();
    for entry in std::fs::read_dir(from).unwrap().map(Result::unwrap) {
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// An installation whose system place has the program `folder`, its file naming `field`.
fn installed(folder: &str, field: &str) -> Install {
    let i = Install::new();
    let system = i.dir.path().join("test-system");
    package(&system.join("programs").join(folder), field);
    for d in [system.clone(), system.join("programs")] {
        std::fs::set_permissions(d, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    i
}

/// A window of the program `name` that is already open.
fn open_window(i: &Install, name: &str) -> Guard {
    let at = i
        .runtime
        .path()
        .join("freesynergy")
        .join(format!("{name}.window.sock"));
    let times = InstanceTimes {
        connect: Duration::from_millis(600),
        answer: Duration::from_millis(600),
    };
    let Ok(Claim::First(guard)) = claim(Some(&at), &[], times) else {
        panic!("first window")
    };
    guard
}

fn picture(i: &Install, words: &[&str]) -> (Output, String) {
    let png = i.runtime.path().join("p.png");
    let mut all = words.to_vec();
    all.extend(["--picture", png.to_str().unwrap()]);
    let out = i.run(&all, "light", &[]);
    let err = support::text(&out.stderr);
    (out, err)
}

#[test]
fn a_a_system_folder_that_names_another_program_is_refused() {
    let i = installed("tasks", "people");
    let people = open_window(&i, "people");
    for words in [&["--program", "tasks"][..], &["tasks"]] {
        let (out, err) = picture(&i, words);
        assert_eq!(out.status.code(), Some(1), "{words:?}: {err}");
        assert!(err.contains("program-name-differs"), "{words:?}: {err}");
    }
    assert!(people.starts.try_recv().is_err(), "people got nothing");
    let out = i.run(&["--program", "tasks", "--check"], "light", &[]);
    let err = support::text(&out.stderr);
    assert!(err.contains("program-name-differs"), "{err}");
    assert_eq!(out.status.code(), Some(1), "{err}");
}

#[test]
fn b_a_loose_folder_that_names_an_installed_program_has_no_identity() {
    let i = installed("tasks", "tasks");
    let tasks = open_window(&i, "tasks");
    let loose = tempfile::tempdir().unwrap();
    let folder = loose.path().join("tasks");
    package(&folder, "tasks");
    let (_, err) = picture(&i, &["--description", folder.to_str().unwrap()]);
    assert!(
        err.contains("description-not-installed: runs without the identity of tasks"),
        "{err}"
    );
    assert!(!err.contains("instance-handed-over"), "{err}");
    assert!(tasks.starts.try_recv().is_err(), "tasks got nothing");
}

#[test]
fn c_the_installed_program_keeps_its_identity() {
    let i = installed("tasks", "tasks");
    let tasks = open_window(&i, "tasks");
    let (out, err) = picture(&i, &["tasks"]);
    assert_eq!(out.status.code(), Some(0), "{err}");
    assert!(err.contains("instance-handed-over"), "{err}");
    assert!(tasks.starts.recv_timeout(Duration::from_secs(2)).is_ok());
}

#[test]
fn d_a_name_that_is_not_installed_stays_as_before() {
    let i = installed("tasks", "tasks");
    let mine = open_window(&i, "mytool");
    let loose = tempfile::tempdir().unwrap();
    let folder = loose.path().join("anything");
    package(&folder, "mytool");
    let (out, err) = picture(&i, &["--description", folder.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0), "{err}");
    assert!(err.contains("instance-handed-over"), "{err}");
    assert!(!err.contains("description-not-installed"), "{err}");
    assert!(mine.starts.recv_timeout(Duration::from_secs(2)).is_ok());
}

#[test]
fn e_check_system_says_a_folder_that_names_another_program() {
    let i = installed("tasks", "people");
    let out = i.run(&["--check-system", "--program", "tasks"], "light", &[]);
    let said = support::text(&out.stdout);
    assert_eq!(out.status.code(), Some(3), "{said}");
    assert!(said.contains("program-name-differs"), "{said}");
}

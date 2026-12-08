//! The binary reads the name it was called by (`argv[0]`). The positive road needs a package in the system place (root), so the rules
//! are tested next to the code (`src/invoked_as.rs`); here: a name that stands for nothing changes nothing, in the real process.
//!
//! Pattern: Characterization test (the same words under two names give the same answer).

#![cfg(unix)]

mod support;
use std::os::unix::process::CommandExt;
use std::process::Command;

fn answer(called: &str, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(support::install::test_host())
        .arg0(called)
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn a_name_without_a_package_behaves_like_fs_starter() {
    for args in [&["--version"][..], &["--help"][..], &["--program", "../x"]] {
        let plain = answer("fs-starter", args);
        for called in ["/usr/bin/fs-no-such-program-here", "fs-", "other-tasks"] {
            assert_eq!(answer(called, args), plain, "{called} {args:?}");
        }
    }
}

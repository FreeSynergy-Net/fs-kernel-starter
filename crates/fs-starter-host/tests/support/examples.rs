//! The built examples of this crate the tests start, and the empty test system of the tests that run in their own process.
//!
//! Pattern: Fixture – finds the test doubles; nothing here reads what is installed on the machine.

#![allow(dead_code)] // each test file uses a part

use std::path::PathBuf;

use fs_starter_host::sources::{Limits, Modules, StarterSources};

/// The fake module service: the EXAMPLE `fs-starter-fake-module` of this crate (see [`example`]).
pub fn fake_module() -> PathBuf {
    example("fs-starter-fake-module")
}

/// The host every test starts instead of the shipped binary: the EXAMPLE `fs-starter-test-host`, the same code over the test system
/// places `<folder of the file>/test-system`, so what is installed on the machine is never read or started (see [`example`]).
pub fn test_host() -> PathBuf {
    example("fs-starter-test-host")
}

/// Copy the program `from` to `to` so that it can be started at once. On Unix the copy is made by a child process: a writer this test
/// process holds is inherited by every child another test thread forks at that moment, and as long as one has it the start of the copy
/// fails with "Text file busy" (the host says `cause=start`). `cp` is the only one that ever has the file open for writing.
pub fn place_program(from: &std::path::Path, to: &std::path::Path) {
    #[cfg(unix)]
    assert!(
        std::process::Command::new("cp")
            .arg("--")
            .args([from, to])
            .status()
            .unwrap()
            .success(),
        "cp {} {}",
        from.display(),
        to.display()
    );
    #[cfg(windows)]
    std::fs::copy(from, to).map(drop).unwrap();
}

/// An EXAMPLE of this crate (not a `[[bin]]`, so no package format ever sees it). `cargo test` builds examples (without a target
/// filter) into `<target>/<profile>/examples/`; the test binary sits in `deps/` (classic layout) or deeper in `build/<package>/<hash>/`
/// (split build dir), so the folders above it are searched. Missing (a run with `--test <name>` builds no examples) is a loud failure,
/// never a silently skipped one.
fn example(name: &str) -> PathBuf {
    let exe = std::env::current_exe().unwrap();
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    exe.ancestors()
        .skip(1)
        .take(6)
        .map(|a| a.join("examples").join(&file))
        .find(|p| p.is_file())
        .unwrap_or_else(|| {
            panic!(
                "the example `{file}` is not built (searched above {}): run `cargo test -p fs-starter-host` (or `cargo build -p fs-starter-host --examples` first)",
                exe.display()
            )
        })
}

/// Test system places with nothing in them (the folder is never made), for the tests that build the sources in their own process.
pub fn no_system() -> fs_starter::SystemPlaces {
    let nowhere = vec![PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("no-system")];
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let me = std::fs::metadata(env!("CARGO_MANIFEST_DIR")).unwrap().uid();
        fs_starter::SystemPlaces::for_test(nowhere, me)
    }
    #[cfg(windows)]
    {
        fs_starter::SystemPlaces::for_test_as_user(nowhere)
    }
}

/// The sources of the starter over [`no_system`].
pub fn no_system_sources() -> StarterSources {
    StarterSources::new(Modules::in_places(&no_system()), Limits::default())
}

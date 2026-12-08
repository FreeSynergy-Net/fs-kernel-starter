//! `fs-starter-test-host`: TEST SUPPORT ONLY, never shipped. The host of `fs-starter`, but its system places are the folder
//! `test-system` next to this file (empty or missing: nothing is installed), so a test never reads or starts what the machine has.
//!
//! Pattern: Dependency Injection (a second composition root; `main.rs` of the shipped binary takes the standard places, this one the
//! test places). It is an example, and it needs `SystemPlaces::for_test` (feature `test-support`, switched on by dev-dependencies only).

use std::process::ExitCode;

use fs_starter::SystemPlaces;

#[path = "../src/composition.rs"]
mod composition;

fn main() -> ExitCode {
    let mut words = std::env::args_os();
    let called = words.next().unwrap_or_default();
    let args: Vec<String> = words.map(|w| w.to_string_lossy().into_owned()).collect();
    let me = std::env::current_exe().expect("the own file");
    let root = me.parent().expect("a folder").join("test-system");
    let places = places(&me, vec![root]);
    fs_starter_host::run_as_in(&composition::registered(), &places, &called, &args)
}

/// The owner of the test places is the owner of this file (who built or copied it runs the test).
#[cfg(unix)]
fn places(me: &std::path::Path, roots: Vec<std::path::PathBuf>) -> SystemPlaces {
    use std::os::unix::fs::MetadataExt;
    let owner = std::fs::metadata(me).expect("the own file").uid();
    SystemPlaces::for_test(roots, owner)
}

#[cfg(windows)]
fn places(_me: &std::path::Path, roots: Vec<std::path::PathBuf>) -> SystemPlaces {
    SystemPlaces::for_test_as_user(roots)
}

//! `fs-starter`: the host as a process. Pattern: Facade; everything is in the library.

use std::process::ExitCode;

mod composition;

fn main() -> ExitCode {
    // SAFETY: the first statement of `main`, before any thread exists
    unsafe { fs_starter_host::env_defaults::apply() };
    let mut words = std::env::args_os();
    let called = words.next().unwrap_or_default();
    let args: Vec<String> = words.map(|w| w.to_string_lossy().into_owned()).collect();
    fs_starter_host::run_as(&composition::registered(), &called, &args)
}

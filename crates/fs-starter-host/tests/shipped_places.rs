//! The shipped binary takes the standard system places and nothing else: a `test-system` folder next to it (what the test host reads)
//! changes nothing. Mutant: a shipped binary that takes its places from next to its file would find the made-up program.
//!
//! Pattern: Characterization test (the same folder and words, the shipped binary and the test host).
//! Unix only: a temp folder of the Windows runner is writable by others, so the test host refuses the package there (and `main.rs` is
//! the same on every system).

#![cfg(unix)]

mod support;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

/// A name no machine has installed (the shipped binary only asks whether it is there).
const NAME: &str = "no-such-program-of-a-test";

/// A copy of `binary` with the made-up data package in `test-system/programs/` next to it, started with `--program NAME --check`.
fn answer(binary: &Path) -> String {
    let dir = support::runtime::Runtime::new();
    let package = dir.path().join("test-system").join("programs").join(NAME);
    std::fs::create_dir_all(&package).unwrap();
    let scaffold = format!("[program]\nname = \"{NAME}\"\n");
    std::fs::write(package.join("scaffold.toml"), scaffold).unwrap();
    for folder in package.ancestors().take(3) {
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let file = fs_kernel_trusted_path::program_file(dir.path(), "fs-starter");
    std::fs::copy(binary, &file).unwrap();
    let mut command = Command::new(&file);
    command
        .args(["--program", NAME, "--check"])
        .env("HOME", dir.path())
        .env("XDG_RUNTIME_DIR", dir.path())
        .env("XDG_DATA_HOME", dir.path())
        .env("XDG_CONFIG_HOME", dir.path());
    // a binary that was just copied can be "busy" while another test forks
    for _ in 0..50 {
        match command.output() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            other => return support::text(&other.unwrap().stderr),
        }
    }
    support::text(&command.output().unwrap().stderr)
}

#[test]
fn only_the_test_host_reads_a_test_system_next_to_it() {
    // the data package is opened by the test host (it names the folder it takes) and unknown to the shipped binary
    let test = answer(&support::install::test_host());
    assert!(test.contains("test-system"), "{test}");
    let shipped = answer(Path::new(env!("CARGO_BIN_EXE_fs-starter")));
    assert!(!shipped.contains("test-system"), "{shipped}");
}

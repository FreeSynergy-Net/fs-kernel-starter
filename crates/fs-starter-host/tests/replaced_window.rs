//! A window that was open during a package upgrade keeps its old program file. A new start must never be handed to it: it passes
//! that place and takes (or reaches) the next one. The upgrade is what a package manager does: a new file is renamed over the old one.
//! Linux only (the host reads the running program file from `/proc`).
//!
//! Pattern: Fixture (a holder of the window place as a real process of its own, from a program file this test replaces).
//! The holder is a copy of this test binary running [`holder_process`]; the new start is a copy of `fs-starter` at the same path.
//!
//! Mutant: hand over without looking at the holder's program file = both tests red.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output};
use std::time::{Duration, Instant};

use fs_starter_host::instance::{Claim, InstanceTimes, claim_with};

mod support;

const HOLD: &str = "FS_TEST_HOLD_WINDOW";

fn any(_: &[String]) -> bool {
    true
}

fn at(runtime: &Path, file: &str) -> PathBuf {
    runtime.join("freesynergy").join(format!("{file}.sock"))
}

/// Not a test of its own: the body of the holder process. Without the variable it does nothing.
#[test]
fn holder_process() {
    let Some(runtime) = std::env::var_os(HOLD).map(PathBuf::from) else {
        return;
    };
    let socket = at(&runtime, "tasks.window");
    let Ok(Claim::First(window)) = claim_with(Some(&socket), &[], InstanceTimes::default(), any)
    else {
        panic!("the holder got no place")
    };
    std::fs::write(runtime.join("held"), "").unwrap();
    // ends by itself if the test dies without killing it
    if window.starts.recv_timeout(Duration::from_secs(120)).is_ok() {
        std::fs::write(runtime.join("received"), "").unwrap();
        std::thread::sleep(Duration::from_secs(60));
    }
}

/// The holder process of this test; killed when dropped, also when an assert fails.
struct Holder(Child);

impl Drop for Holder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A freshly copied program can be "busy" for a moment while a parallel test forks.
fn when_not_busy<T>(mut run: impl FnMut() -> std::io::Result<T>) -> T {
    let began = Instant::now();
    loop {
        match run() {
            Err(e)
                if e.kind() == std::io::ErrorKind::ExecutableFileBusy
                    && began.elapsed() < Duration::from_secs(10) =>
            {
                std::thread::sleep(Duration::from_millis(20));
            }
            done => return done.unwrap(),
        }
    }
}

/// A window held from `<runtime>/bin/fs-starter`, then that file replaced by the host under test.
fn upgraded_under_an_open_window(runtime: &Path) -> (Holder, PathBuf) {
    let bin = runtime.join("bin");
    std::fs::create_dir(&bin).unwrap();
    let program = bin.join("fs-starter");
    std::fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
    let holder = Holder(when_not_busy(|| {
        Command::new(&program)
            .args(["--exact", "holder_process", "--nocapture"])
            .env(HOLD, runtime)
            .spawn()
    }));
    let began = Instant::now();
    while !runtime.join("held").exists() {
        assert!(began.elapsed() < Duration::from_secs(20), "no holder");
        std::thread::sleep(Duration::from_millis(20));
    }
    let next = bin.join("fs-starter.new");
    std::fs::copy(support::install::test_host(), &next).unwrap();
    std::fs::rename(&next, &program).unwrap();
    (holder, program)
}

/// A start of the installed file. `--picture` opens no window on the screen and takes the place only to learn who has it.
fn start(program: &Path, runtime: &Path) -> Output {
    when_not_busy(|| {
        Command::new(program)
            .args([&support::tasks(), "--picture"])
            .arg(runtime.join("p.png"))
            .env("HOME", runtime)
            .env("XDG_DATA_HOME", runtime)
            .env("XDG_CONFIG_HOME", runtime)
            .env("XDG_RUNTIME_DIR", runtime)
            .env("LANG", "en_US.UTF-8")
            .env("LC_ALL", "en_US.UTF-8")
            .env_remove("LANGUAGE")
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .output()
    })
}

/// Without the isolation marks the texts put around a name.
fn plain(text: &str) -> String {
    text.chars()
        .filter(|c| !('\u{2066}'..='\u{2069}').contains(c))
        .collect()
}

#[test]
fn a_start_is_not_handed_to_a_window_of_the_replaced_file() {
    let runtime = support::runtime::Runtime::new();
    let (_holder, program) = upgraded_under_an_open_window(runtime.path());
    let out = start(&program, runtime.path());
    let err = plain(&support::text(&out.stderr));
    assert!(!err.contains("instance-handed-over"), "{err}");
    // the start went on to draw: with an adapter the picture is there, without one it says so
    assert!(
        runtime.path().join("p.png").exists() || err.contains("no graphics"),
        "{err}"
    );
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        !runtime.path().join("received").exists(),
        "the old window was asked"
    );
    assert!(
        err.contains("The window of Tasks from before the update is still open, please close it"),
        "{err}"
    );
}

#[test]
fn a_third_start_reaches_the_window_behind_the_replaced_one() {
    let runtime = support::runtime::Runtime::new();
    let (_holder, program) = upgraded_under_an_open_window(runtime.path());
    let Ok(Claim::First(second)) = claim_with(
        Some(&at(runtime.path(), "tasks.window-2")),
        &[],
        InstanceTimes::default(),
        any,
    ) else {
        panic!("the second window")
    };
    let out = start(&program, runtime.path());
    let err = plain(&support::text(&out.stderr));
    assert_eq!(out.status.code(), Some(0), "{err}");
    assert!(err.contains("instance-handed-over"), "{err}");
    assert!(
        second.starts.recv_timeout(Duration::from_secs(2)).is_ok(),
        "{err}"
    );
    assert!(
        !runtime.path().join("received").exists(),
        "the old window was asked"
    );
    assert!(err.contains("Tasks is already open"), "{err}");
}

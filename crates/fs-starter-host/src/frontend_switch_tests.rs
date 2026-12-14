//! The frontend switch with fakes for every port: what is asked is refused before anything starts, a failure keeps the old window, and
//! the old window is closed only after the new one is ready. The real process port is proven with small programs (Unix).
//!
//! Pattern: none - tests.

use std::sync::{Arc, Mutex};

use fs_forms_run::SWITCH_UNAVAILABLE;

use super::*;

type Log = Arc<Mutex<Vec<String>>>;

fn said(log: &Log) -> Vec<String> {
    log.lock().expect("lock").clone()
}

/// How the fake new window behaves.
#[derive(Clone, Copy)]
enum Window {
    Comes,
    NotStarted,
    NeverReady,
}

struct FakeWindows(Window, Log);
struct FakeStarted(bool, Log);
struct FakeOld(Log);
struct FakeKeeper(bool, Log);

impl NewWindow for FakeWindows {
    fn open(&self, frontend: &FrontendRef) -> Result<Box<dyn Started>, Coded> {
        self.1
            .lock()
            .expect("lock")
            .push(format!("open {frontend}"));
        match self.0 {
            Window::NotStarted => Err(Coded::new(SWITCH_FAILED)),
            Window::Comes => Ok(Box::new(FakeStarted(true, Arc::clone(&self.1)))),
            Window::NeverReady => Ok(Box::new(FakeStarted(false, Arc::clone(&self.1)))),
        }
    }
}

impl Started for FakeStarted {
    fn ready(&mut self) -> bool {
        self.1.lock().expect("lock").push("ready".into());
        self.0
    }
}

impl OldWindow for FakeOld {
    fn close(&self) {
        self.0.lock().expect("lock").push("close old".into());
    }
}

impl ChoiceKeeper for FakeKeeper {
    fn keep(&self, frontend: &FrontendRef) -> Result<(), Coded> {
        self.1
            .lock()
            .expect("lock")
            .push(format!("keep {frontend}"));
        if self.0 {
            Ok(())
        } else {
            Err(Coded::new(SWITCH_FAILED))
        }
    }
}

const CALENDARS: &str = "net.freesynergy.Calendars";

fn switch(window: Window, keeps: bool) -> (FrontendSwitch, Log) {
    let log = Log::default();
    let known = ["calendar", "board"].map(|id| FrontendRef::parse(id).expect("id"));
    let parts = SwitchParts {
        windows: Box::new(FakeWindows(window, Arc::clone(&log))),
        old: Box::new(FakeOld(Arc::clone(&log))),
        keeper: Box::new(FakeKeeper(keeps, Arc::clone(&log))),
    };
    let program = ProgramRef::parse(CALENDARS).expect("program");
    (FrontendSwitch::new(program, known.to_vec(), parts), log)
}

fn ask(switch: &FrontendSwitch, program: &str, frontend: &str) -> Result<(), Coded> {
    let program = ProgramRef::parse(program).expect("program");
    switch.open_with(&program, &FrontendRef::parse(frontend).expect("frontend"))
}

fn code(result: Result<(), Coded>) -> String {
    result.expect_err("refused").code
}

#[test]
fn an_unknown_frontend_is_refused_and_nothing_is_started() {
    let (switch, log) = switch(Window::Comes, true);
    assert_eq!(code(ask(&switch, CALENDARS, "ghost")), FRONTEND_UNKNOWN);
    assert!(said(&log).is_empty(), "{:?}", said(&log));
}

#[test]
fn another_program_is_refused_and_nothing_is_started() {
    let (switch, log) = switch(Window::Comes, true);
    assert_eq!(
        code(ask(&switch, "net.freesynergy.Tasks", "board")),
        PROGRAM_OTHER
    );
    assert!(said(&log).is_empty(), "{:?}", said(&log));
}

#[test]
fn a_new_window_that_cannot_start_keeps_the_old_window_and_the_choice() {
    let (switch, log) = switch(Window::NotStarted, true);
    assert_eq!(code(ask(&switch, CALENDARS, "board")), SWITCH_FAILED);
    assert_eq!(said(&log), ["open board"], "no keep, no close");
}

#[test]
fn a_new_window_that_does_not_come_up_keeps_the_old_window_and_the_choice() {
    let (switch, log) = switch(Window::NeverReady, true);
    assert_eq!(code(ask(&switch, CALENDARS, "board")), SWITCH_FAILED);
    assert_eq!(said(&log), ["open board", "ready"], "no keep, no close");
}

#[test]
fn the_old_window_is_closed_only_after_the_new_one_is_ready_and_the_choice_kept() {
    let (switch, log) = switch(Window::Comes, true);
    ask(&switch, CALENDARS, "board").expect("switched");
    assert_eq!(
        said(&log),
        ["open board", "ready", "keep board", "close old"]
    );
}

#[test]
fn a_choice_that_cannot_be_kept_leaves_both_windows_and_says_so() {
    let (switch, log) = switch(Window::Comes, false);
    assert_eq!(code(ask(&switch, CALENDARS, "board")), SWITCH_FAILED);
    assert_eq!(said(&log), ["open board", "ready", "keep board"]);
}

#[test]
fn the_null_object_of_the_port_is_not_this_switch() {
    // the lines stay locked without a switch: `NoOpenWith` says it cannot (the code of the forms contract)
    let program = ProgramRef::parse(CALENDARS).expect("program");
    let frontend = FrontendRef::parse("board").expect("frontend");
    assert_eq!(
        code(fs_forms_run::NoOpenWith.open_with(&program, &frontend)),
        SWITCH_UNAVAILABLE
    );
}

#[cfg(unix)]
mod process {
    use std::path::PathBuf;
    use std::time::Duration;

    use super::*;
    use crate::frontend_switch_real::{FRONTEND_WORD, ProcessWindows};

    fn sh(script: &str) -> ProcessWindows {
        let words = ["-c".to_owned(), script.to_owned(), "sh".to_owned()];
        ProcessWindows::new(PathBuf::from("/bin/sh"), &words).with_grace(Duration::from_millis(300))
    }

    #[test]
    fn the_id_is_one_array_word_with_an_equals_sign_and_no_shell_reads_it() {
        let dir = tempfile::tempdir().expect("folder");
        let out = dir.path().join("words");
        // the id is a frontend id; even so it reaches the program as ONE word `--frontend=<id>`, after the program's own words
        let script = format!("printf '%s\\n' \"$@\" > '{}'", out.display());
        let mut started = sh(&script)
            .open(&FrontendRef::parse("board").expect("id"))
            .expect("started");
        assert!(!started.ready(), "the fake program ended at once");
        let text = std::fs::read_to_string(&out).expect("written");
        assert_eq!(
            text.lines().collect::<Vec<_>>(),
            [format!("{FRONTEND_WORD}board"), "--new-instance".to_owned()]
        );
    }

    #[test]
    fn a_process_still_there_after_the_grace_time_is_ready_and_one_that_ended_is_not() {
        let id = FrontendRef::parse("board").expect("id");
        let mut up = sh("sleep 5").open(&id).expect("started");
        assert!(up.ready());
        let mut gone = sh("exit 3").open(&id).expect("started");
        assert!(!gone.ready());
    }

    #[test]
    fn a_program_file_that_is_not_there_is_a_failed_switch() {
        let windows = ProcessWindows::new(PathBuf::from("/nonexistent/fs-starter"), &[]);
        let refused = windows
            .open(&FrontendRef::parse("board").expect("id"))
            .err()
            .expect("refused");
        assert_eq!(refused.code, SWITCH_FAILED);
    }

    #[test]
    fn the_words_of_the_running_window_lose_their_frontend_and_their_new_instance_flag() {
        let words: Vec<String> = [
            "--description",
            "/p",
            "--frontend",
            "calendar",
            "--new-instance",
            "--style",
            "soft",
        ]
        .map(str::to_owned)
        .to_vec();
        let dir = tempfile::tempdir().expect("folder");
        let out = dir.path().join("words");
        let mut all = vec![
            "-c".to_owned(),
            format!("printf '%s\\n' \"$@\" > '{}'", out.display()),
            "sh".to_owned(),
        ];
        all.extend(words);
        let windows = ProcessWindows::new(PathBuf::from("/bin/sh"), &all)
            .with_grace(Duration::from_millis(300));
        let mut started = windows
            .open(&FrontendRef::parse("board").expect("id"))
            .expect("started");
        assert!(!started.ready());
        let text = std::fs::read_to_string(&out).expect("written");
        assert_eq!(
            text.lines().collect::<Vec<_>>(),
            [
                "--description",
                "/p",
                "--style",
                "soft",
                "--frontend=board",
                "--new-instance"
            ]
        );
    }
}

#[cfg(target_os = "linux")]
mod reaping {
    use std::process::Command;
    use std::time::{Duration, Instant};

    use crate::frontend_switch_real::Reaper;

    #[test]
    fn a_handed_over_child_is_reaped_when_it_ends_and_the_caller_does_not_wait() {
        let child = Command::new("/bin/sh")
            .args(["-c", "sleep 0.3"])
            .spawn()
            .expect("started");
        let at = std::path::PathBuf::from(format!("/proc/{}", child.id()));
        let asked = Instant::now();
        Reaper::hand_over(child);
        assert!(
            asked.elapsed() < Duration::from_millis(200),
            "no wait on the caller"
        );
        let end = Instant::now() + Duration::from_secs(5);
        while at.exists() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!at.exists(), "a zombie would keep its /proc entry");
    }
}

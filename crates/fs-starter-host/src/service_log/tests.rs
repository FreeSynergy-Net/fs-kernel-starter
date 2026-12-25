//! The log of a module service: output of a fake module in the file, appended headers, rotation, an unwritable place, a bad name.
//!
//! Pattern: Fixture (a fake module is a shell that prints one line to each stream; the place is a temporary folder; the clock is fixed).

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use fs_rpc::ServerStarter;

use super::LoggedStarter;
use crate::state_place::StatePlace;
use fs_kernel_types::{Clock, Utc};

struct Fixed;

impl Clock for Fixed {
    fn now(&self) -> Utc {
        Utc::parse("2026-12-14T09:30:05.000Z").expect("a fixed moment")
    }
}

#[cfg(unix)]
fn fake(out: &str, err: &str) -> (&'static str, Vec<String>) {
    (
        "sh",
        vec!["-c".into(), format!("echo {out}; echo {err} >&2")],
    )
}

#[cfg(windows)]
fn fake(out: &str, err: &str) -> (&'static str, Vec<String>) {
    (
        "cmd",
        vec!["/C".into(), format!("echo {out} & echo {err} 1>&2")],
    )
}

type Said = Arc<Mutex<Vec<String>>>;

fn starter(state: &Path, module: &str, limit: u64) -> (LoggedStarter, Said) {
    let said: Said = Arc::default();
    let sink = said.clone();
    let (program, args) = fake("from-stdout", "from-stderr");
    let starter = LoggedStarter::new(program, args, module, "0.3.5", limit)
        .with_place(Some(StatePlace::in_folder(state)))
        .with_clock(Arc::new(Fixed))
        .with_say(move |line| sink.lock().unwrap().push(line.to_owned()));
    (starter, said)
}

/// The log text once it holds `lines` lines that are not headers (the module is detached: wait for it).
fn read(file: &Path, lines: usize) -> String {
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let have = text.lines().filter(|l| !l.starts_with("# ")).count();
        if have >= lines || Instant::now() > until {
            return text;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn both_streams_are_in_the_log_with_a_header_and_private_modes() {
    let state = tempfile::tempdir().unwrap();
    let (s, said) = starter(state.path(), "groups", 1 << 20);
    s.start().unwrap();
    let log = state.path().join("logs/groups.log");
    let text = read(&log, 2);
    assert!(text.contains("from-stdout"), "{text}");
    assert!(text.contains("from-stderr"), "{text}");
    let header = text
        .lines()
        .find(|l| l.starts_with("# "))
        .expect("a header");
    assert!(
        header.starts_with("# 2026-12-14T09:30:05.000Z start module=groups pid=")
            && header.ends_with(" version=0.3.5"),
        "{header}"
    );
    assert!(said.lock().unwrap().is_empty());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&log), 0o600);
        assert_eq!(mode(&state.path().join("logs")), 0o700);
    }
}

#[test]
fn a_second_start_appends_and_writes_a_second_header() {
    let state = tempfile::tempdir().unwrap();
    let (s, _) = starter(state.path(), "groups", 1 << 20);
    s.start().unwrap();
    let log = state.path().join("logs/groups.log");
    read(&log, 2);
    s.start().unwrap();
    let text = read(&log, 4);
    assert_eq!(
        text.lines().filter(|l| l.starts_with("# ")).count(),
        2,
        "{text}"
    );
    assert_eq!(text.matches("from-stdout").count(), 2, "{text}");
}

#[test]
fn a_log_over_the_limit_is_rotated_once_and_the_old_one_is_replaced() {
    let state = tempfile::tempdir().unwrap();
    let logs = state.path().join("logs");
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(logs.join("groups.log"), "x".repeat(100)).unwrap();
    std::fs::write(logs.join("groups.log.1"), "older").unwrap();
    let (s, _) = starter(state.path(), "groups", 50);
    s.start().unwrap();
    let text = read(&logs.join("groups.log"), 2);
    assert_eq!(
        std::fs::read_to_string(logs.join("groups.log.1")).unwrap(),
        "x".repeat(100)
    );
    assert!(
        !text.contains("xxxx") && text.contains("from-stdout"),
        "{text}"
    );
    // under the limit: appended, not rotated again
    let (again, _) = starter(state.path(), "groups", 10_000);
    again.start().unwrap();
    assert_eq!(
        std::fs::read_to_string(logs.join("groups.log.1")).unwrap(),
        "x".repeat(100)
    );
}

#[cfg(unix)]
#[test]
fn an_unwritable_place_lets_the_module_start_and_says_so_once() {
    use std::os::unix::fs::PermissionsExt;
    let state = tempfile::tempdir().unwrap();
    std::fs::set_permissions(state.path(), std::fs::Permissions::from_mode(0o500)).unwrap();
    let (s, said) = starter(state.path(), "groups", 1 << 20);
    let started = s.start();
    let blocked = !state.path().join("logs").exists();
    std::fs::set_permissions(state.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    started.expect("the module starts without a log");
    if blocked {
        let said = said.lock().unwrap();
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(
            said[0].starts_with("fs-starter: yellow service-log-unavailable module=groups reason="),
            "{said:?}"
        );
    } // else the test runs as a user who may write everywhere (root): nothing to prove
}

#[test]
fn a_module_name_with_a_separator_is_refused() {
    let state = tempfile::tempdir().unwrap();
    for bad in ["../evil", "a/b", "a\\b", ".hidden", ""] {
        let (s, said) = starter(state.path(), bad, 1 << 20);
        s.start().unwrap(); // the module still starts, without a log
        let said = said.lock().unwrap();
        assert!(
            said.len() == 1 && said[0].ends_with("reason=name"),
            "{bad}: {said:?}"
        );
    }
    assert!(
        !state.path().join("logs").exists(),
        "no folder, no file for a refused name"
    );
    assert!(!state.path().parent().unwrap().join("evil.log").exists());
}

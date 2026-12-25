//! After a package upgrade the old module service still runs. The host never works with it: it asks it to save, ends it and starts the
//! installed one; where it cannot, the window says so in one sentence. The upgrade is what a package manager does: a new file is renamed
//! over `service`. Linux only (the host reads the running program file from `/proc`).
//!
//! Pattern: Fixture (the fake module as a real service process) + counter-proof (a current and a foreign service keep their process).
//!
//! Mutants: no check before `ensure_single` = the old process is still the listener (red); end without looking at the program file =
//! the current and the foreign service lose their process (red); end without a save = the service without a heartbeat is gone (red).

#![cfg(target_os = "linux")]

mod support;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use fs_forms_run::{Records, Sources};
use support::inproc::{InProc, setup};
use support::install::{GOOD_FORMS, commands, fake_module, place_program};

/// One test at a time: they share the socket of the module.
static ONE: Mutex<()> = Mutex::new(());

const RANGE: &str = "groups@>=0.1.0, <0.2.0";

fn fixture() -> (MutexGuard<'static, ()>, InProc, PathBuf) {
    let one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let s = setup("groups", GOOD_FORMS, &commands("groups", "0.1.0"), 1500);
    gone(&s.socket);
    let service = s
        .sources
        .modules()
        .find("groups")
        .unwrap()
        .folder()
        .unwrap()
        .join("service");
    (one, s, service)
}

/// The process that listens on `socket`, if one does.
fn listener(socket: &Path) -> Option<i32> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let stream = tokio::net::UnixStream::connect(socket).await.ok()?;
        stream.peer_cred().ok()?.pid()
    })
}

/// End the service the test before left running (this test binary's own runtime folder) and wait until nothing listens. Waiting for
/// the idle time would not do: every look is a connection and starts it again.
fn gone(socket: &Path) {
    let began = Instant::now();
    while let Some(pid) = listener(socket) {
        let _ = Command::new("kill").arg(pid.to_string()).status();
        assert!(began.elapsed() < Duration::from_secs(15), "still listening");
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn connect(s: &InProc) -> std::sync::Arc<dyn Records> {
    s.sources
        .clone()
        .named("tasks")
        .connect(RANGE, None, Path::new(""))
        .expect("records, or records that say why not")
}

/// What a package upgrade does to the program file: a new file renamed over the old one.
fn upgrade(service: &Path) {
    let next = service.with_extension("new");
    place_program(&fake_module(), &next);
    std::fs::rename(&next, service).unwrap();
}

/// A service this test started by hand; killed when dropped, also when an assert fails.
struct Service(Child);

impl Service {
    fn pid(&self) -> Option<i32> {
        i32::try_from(self.0.id()).ok()
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A service started from `program`, waited for until it listens.
fn started(program: &Path, mode: &str, socket: &Path) -> Service {
    let child = Service(
        Command::new(program)
            .arg("serve")
            .env("FAKE_MODE", mode)
            .spawn()
            .unwrap(),
    );
    let began = Instant::now();
    while listener(socket).is_none() {
        assert!(began.elapsed() < Duration::from_secs(10), "did not listen");
        std::thread::sleep(Duration::from_millis(20));
    }
    child
}

#[test]
fn a_service_of_the_installed_file_stays() {
    let (_one, s, service) = fixture();
    let child = started(&service, "", &s.socket);
    let records = connect(&s);
    assert_eq!(records.unavailable(), None);
    assert_eq!(listener(&s.socket), child.pid());
    drop(records);
}

#[test]
fn a_service_of_the_replaced_file_is_ended_and_the_installed_one_started() {
    let (_one, s, service) = fixture();
    let mut child = started(&service, "", &s.socket);
    let old = listener(&s.socket);
    upgrade(&service);
    let records = connect(&s);
    assert_eq!(records.unavailable(), None);
    let new = listener(&s.socket);
    assert!(new.is_some() && new != old, "old={old:?} new={new:?}");
    assert!(
        child.0.wait().unwrap().success(),
        "the old one ended in order"
    );
}

#[test]
fn a_service_of_another_program_file_is_never_ended() {
    let (_one, s, service) = fixture();
    // the same module name in another folder: not the file of this module, so not ours to end
    let other = tempfile::tempdir().unwrap();
    let foreign = other.path().join("service");
    place_program(&fake_module(), &foreign);
    let child = started(&foreign, "", &s.socket);
    upgrade(&service);
    let records = connect(&s);
    assert_eq!(listener(&s.socket), child.pid());
    drop(records);
}

/// A service of the replaced file that gives no heartbeat (the beat file stale, as on the user's machine after an upgrade) cannot save, but it
/// still answers `Control.stop`: it is ended without a save and the installed file is started. Mutant: `None` of the save kept as "stays" =
/// the old process stays the listener and the person gets the sentence (red).
#[test]
fn a_replaced_service_without_a_heartbeat_is_ended_unsaved_and_the_installed_one_started() {
    let (_one, s, service) = fixture();
    let mut child = started(&service, "nobeat", &s.socket);
    let old = listener(&s.socket);
    upgrade(&service);
    let records = connect(&s);
    assert_eq!(records.unavailable(), None);
    let new = listener(&s.socket);
    assert!(new.is_some() && new != old, "old={old:?} new={new:?}");
    assert!(child.0.wait().unwrap().success(), "the old one ended");
}

/// A replaced service of the NEW family (it beats on `<module>.sock.beat`) with unsaved data is SAVED first, never ended unsaved: the save is
/// asked on the name that answers. Mutant: the save asked on the old name only (the service is ended with no save; the mark is missing: red).
#[test]
fn a_replaced_new_family_service_is_saved_before_it_is_ended() {
    let (_one, s, service) = fixture();
    let mark = s.socket.with_extension("mark");
    let mut child = Service(
        Command::new(&service)
            .arg("serve")
            .env("FAKE_MODE", "newbeat")
            .env("FAKE_SAVE_MARK", &mark)
            .spawn()
            .unwrap(),
    );
    let began = Instant::now();
    while listener(&s.socket).is_none() {
        assert!(began.elapsed() < Duration::from_secs(10), "did not listen");
        std::thread::sleep(Duration::from_millis(20));
    }
    let old = listener(&s.socket);
    upgrade(&service);
    let records = connect(&s);
    assert_eq!(records.unavailable(), None);
    let new = listener(&s.socket);
    assert!(new.is_some() && new != old, "old={old:?} new={new:?}");
    assert!(child.0.wait().unwrap().success(), "the old one ended");
    assert!(mark.exists(), "the save was asked on the new beat name");
}

/// A replaced service that is stuck (it listens, answers nothing, gives no heartbeat) cannot be ended without a signal, and the host sends none:
/// the person gets the sentence with the process id, and the process stays. Mutant: no pid in the sentence (red); a signal sent (the process
/// is gone: red).
#[test]
fn a_stuck_replaced_service_stays_and_the_sentence_names_its_process_id() {
    let (_one, s, service) = fixture();
    let child = started(&service, "hung", &s.socket);
    let pid = child.pid().expect("the listener");
    upgrade(&service);
    let records = connect(&s);
    let said = records.unavailable().expect("the sentence");
    assert!(said.contains(&format!("kill {pid}")), "{said:?}");
    assert!(records.forms().is_empty());
    assert_eq!(listener(&s.socket), Some(pid));
}

/// The window is open and holds its module; then the package is upgraded. The next read goes over the same handle and must not be
/// answered by the old process. Mutant: no upkeep before a job = the old process stays the listener (red).
#[test]
fn a_service_replaced_while_the_window_is_open_is_not_read_again() {
    let (_one, s, service) = fixture();
    let records = connect(&s);
    let old = listener(&s.socket);
    assert!(old.is_some());
    upgrade(&service);
    records.reread().expect("read again");
    assert_eq!(records.stale(), None);
    let new = listener(&s.socket);
    assert!(new.is_some() && new != old, "old={old:?} new={new:?}");
}

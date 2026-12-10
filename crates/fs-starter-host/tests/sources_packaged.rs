//! A packaged module whose socket is taken by another program file while the window is open: nothing goes over the held handle to it,
//! neither a read (the check before a job) nor a write at level 2 (which has no such check: the new connection of the hold is refused),
//! and the foreign process is not ended. Linux only (the host reads the running program file from `/proc`).
//!
//! Pattern: Fixture (the fake module as a service process, the shipped check asked as for a packaged module) + counter-proof (the same write before).
//!
//! Mutants: `admit` answers `Ok` = the write is accepted by the foreign service (red).

#![cfg(target_os = "linux")]

mod support;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use fs_forms_run::{Coded, Invocation, Records, SourceId};
use fs_starter_host::ServiceCheck;
use fs_starter_host::sources::{Known, ReplacedServices};
use futures::future::LocalBoxFuture;
use support::inproc::{commands_of, setup};
use support::install::{fake_module, place_program};

const FORMS: &str = r#"[{"name":"cards-in-columns","version":"1.0","type":"Card","map":{"label":"title"},"fields":{"title":"text"}}]"#;

/// The shipped check, asked as for a packaged module. A made-up folder cannot be a packaged module itself: its service file must pass
/// the check of the real system places.
struct AsPackaged;

fn packaged(known: &Known) -> Known {
    Known::in_folder(
        known.name.clone(),
        known.version.clone(),
        known.contract_version.clone(),
        known.folder().unwrap(),
        true,
    )
    .unwrap()
}

impl ServiceCheck for AsPackaged {
    fn renew<'a>(
        &'a self,
        known: &'a Known,
        installed: &'a Path,
        socket: &'a Path,
        limit: Duration,
    ) -> LocalBoxFuture<'a, Result<(), Coded>> {
        Box::pin(async move {
            ReplacedServices
                .renew(&packaged(known), installed, socket, limit)
                .await
        })
    }

    fn admit<'a>(
        &'a self,
        known: &'a Known,
        installed: &'a Path,
        socket: &'a Path,
    ) -> LocalBoxFuture<'a, Result<(), Coded>> {
        Box::pin(async move {
            ReplacedServices
                .admit(&packaged(known), installed, socket)
                .await
        })
    }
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

fn waits_for(what: &str, ok: impl Fn() -> bool) {
    let began = Instant::now();
    while !ok() {
        assert!(began.elapsed() < Duration::from_secs(10), "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A process this test started; killed when dropped.
struct Foreign(Child);

impl Drop for Foreign {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn another_program_file_on_the_socket_of_a_packaged_module_gets_nothing_over_the_held_handle() {
    let s = setup("cards", FORMS, &commands_of("cards", "card.move"), 20000);
    let elsewhere = tempfile::Builder::new().prefix("he").tempdir().unwrap();
    let foreign: PathBuf = elsewhere.path().join("service");
    place_program(&fake_module(), &foreign);
    let window = s
        .sources
        .clone()
        .registered(&support::composition::registered().services(AsPackaged))
        .connect_held("cards@>=0.1.0, <0.2.0", |_| {})
        .expect("read and hold at level 2");
    let call = Invocation {
        source: SourceId::UNSAID,
        form: "cards-in-columns".into(),
        command: "card.move".into(),
        record: Some("c1".into()),
        args: vec![("column".into(), "done".into())],
        expect: None,
    };
    let writer = window.writer().expect("a writer");
    writer
        .invoke(&call)
        .expect("the installed service takes it");

    let socket = s.socket.clone();
    let installed = listener(&socket).expect("the service the window started");
    let other_socket = elsewhere.path().join("freesynergy/cards.sock");
    let other = Foreign(
        Command::new(&foreign)
            .arg("serve")
            .env("XDG_RUNTIME_DIR", elsewhere.path())
            .spawn()
            .unwrap(),
    );
    let theirs = i32::try_from(other.0.id()).ok();
    waits_for("the foreign one listens", || {
        listener(&other_socket) == theirs
    });
    // its socket takes the path of the module's, then the installed service is killed (it cannot unlink the path on its way out)
    std::fs::rename(&other_socket, &socket).unwrap();
    assert!(
        Command::new("kill")
            .args(["-9", &installed.to_string()])
            .status()
            .unwrap()
            .success()
    );
    waits_for("the installed one is gone", || {
        std::fs::read_link(format!("/proc/{installed}/exe")).is_err()
    });
    // the hold notices the loss with the first call and connects again by itself: asked for long enough to meet the new connection
    for _ in 0..20 {
        assert!(
            writer.invoke(&call).is_err(),
            "the write reached a stranger"
        );
        std::thread::sleep(Duration::from_millis(150));
    }
    window
        .reread()
        .expect("a failed read is said, not returned");
    assert!(window.stale().is_some(), "the read reached a stranger");
    assert_eq!(listener(&socket), theirs, "the foreign one is not ended");
}

//! The decision over made-up facts: which listening process stays, which is ended, which is never touched.
//!
//! Pattern: Table test (one row per kind of process); one run of `renew` over a real socket held by this test process.

use std::path::Path;
use std::time::Duration;

use fs_rpc::{Image, Own, Peer};

use super::OUTDATED;
use super::linux::{Act, act, admit, renew};
use crate::holder::{Seen, judge};
use crate::sources::known::Known;
use crate::sources::range::version;
use crate::sources::service::{UNREACHABLE, cause};

const ME: u32 = 1000;
const FILE: &str = "/usr/libexec/freesynergy/modules/planning/service";

fn image(ino: u64, path: &str) -> Image {
    Image {
        dev: 7,
        ino,
        path: path.into(),
    }
}

fn peer(uid: u32, exe: Option<Image>) -> Peer {
    Peer {
        pid: 900,
        uid,
        start: Some(4242),
        exe,
    }
}

#[test]
fn only_a_replaced_file_of_this_user_and_this_module_is_ours_to_end() {
    let own = Own {
        pid: 500,
        uid: ME,
        exe: image(10, FILE),
    };
    let person = "/usr/libexec/freesynergy/modules/person/service";
    for (peer, seen) in [
        (peer(ME, Some(image(10, FILE))), Seen::Current),
        (peer(ME, Some(image(9, FILE))), Seen::Replaced),
        (peer(ME, Some(image(11, person))), Seen::Stranger),
        (peer(ME, None), Seen::Stranger),
        (peer(0, Some(image(9, FILE))), Seen::ForeignUser),
        (peer(0, Some(image(10, FILE))), Seen::ForeignUser),
        (peer(u32::MAX, Some(image(9, FILE))), Seen::ForeignUser),
    ] {
        assert_eq!(judge(&peer, &own), seen, "{peer:?}");
    }
}

#[test]
fn after_the_judgement_only_a_replaced_one_is_ended_and_a_wrong_one_is_not_used() {
    let other = Err((OUTDATED, "other-program"));
    let foreign = || Err((UNREACHABLE, "foreign-user"));
    for (seen, packaged, done) in [
        (Seen::Current, true, Ok(Act::Use)),
        (Seen::Current, false, Ok(Act::Use)),
        (Seen::Replaced, true, Ok(Act::End)),
        (Seen::Replaced, false, Ok(Act::End)),
        (Seen::Stranger, false, Ok(Act::Use)),
        (Seen::Stranger, true, other),
        (Seen::ForeignUser, true, foreign()),
        (Seen::ForeignUser, false, foreign()),
    ] {
        assert_eq!(act(&seen, packaged), done, "{seen:?} packaged={packaged}");
    }
}

fn planning(folder: &std::path::Path, packaged: bool) -> Known {
    let v = version("1.0.0").unwrap();
    Known::in_folder("planning", v.clone(), v, folder, packaged).unwrap()
}

/// The refusal leaves `renew` itself: this test process listens on the socket, so for a packaged module whose installed file is
/// another one it is a stranger of the same user.
#[tokio::test]
async fn renew_passes_the_refusal_on() {
    let dir = tempfile::tempdir().unwrap();
    let installed = dir.path().join("service");
    std::fs::write(&installed, "").unwrap();
    let socket = dir.path().join("s");
    let _listening = tokio::net::UnixListener::bind(&socket).unwrap();
    let known = |packaged| planning(dir.path(), packaged);
    let limit = Duration::from_secs(1);
    let refused = renew(&known(true), &installed, &socket, limit)
        .await
        .unwrap_err();
    assert_eq!(refused, cause(OUTDATED, "planning", "other-program"));
    // a bundled module may be served by another build
    assert!(
        renew(&known(false), &installed, &socket, limit)
            .await
            .is_ok()
    );
}

/// `admit` refuses what `renew` refuses, and ends nothing: nobody listening is refused too, and a stranger of a packaged module.
#[tokio::test]
async fn admit_refuses_a_stranger_of_a_packaged_module_only() {
    let dir = tempfile::tempdir().unwrap();
    let installed = dir.path().join("service");
    std::fs::write(&installed, "").unwrap();
    let socket = dir.path().join("s");
    let known = |packaged| planning(dir.path(), packaged);
    assert_eq!(
        admit(&known(true), &installed, &socket).await.unwrap_err(),
        cause(UNREACHABLE, "planning", "no-listener")
    );
    let _listening = tokio::net::UnixListener::bind(&socket).unwrap();
    assert_eq!(
        admit(&known(true), &installed, &socket).await.unwrap_err(),
        cause(OUTDATED, "planning", "other-program")
    );
    assert!(admit(&known(false), &installed, &socket).await.is_ok());
    let gone = dir.path().join("gone");
    assert_eq!(
        admit(&known(false), &gone, &socket).await.unwrap_err(),
        cause(OUTDATED, "planning", "installed-unreadable")
    );
}

/// Waits until the socket really refuses a connection. Dropping the listener closes ITS descriptor, but a process another test forks at that
/// moment holds a copy until its `exec`, so for that short while the socket still listens (seen once under full load); the wait is for that
/// event, bounded, never a fixed pause.
async fn refused(socket: &Path) {
    for _ in 0..400 {
        if tokio::net::UnixStream::connect(socket).await.is_err() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the socket still listens after its listener was dropped");
}

/// A program that accepts the connection of the hold and then stops listening (it keeps the connection) is not admitted: neither with
/// its socket path left behind nor with the path removed.
#[tokio::test]
async fn admit_refuses_a_listener_that_went_away_behind_a_connection() {
    let dir = tempfile::tempdir().unwrap();
    let installed = dir.path().join("service");
    std::fs::write(&installed, "").unwrap();
    let socket = dir.path().join("s");
    let known = planning(dir.path(), false);
    let listening = tokio::net::UnixListener::bind(&socket).unwrap();
    let held = tokio::net::UnixStream::connect(&socket).await.unwrap();
    let accepted = listening.accept().await.unwrap();
    drop(listening);
    refused(&socket).await;
    let gone = cause(UNREACHABLE, "planning", "no-listener");
    assert_eq!(
        admit(&known, &installed, &socket).await.unwrap_err(),
        gone.clone()
    );
    std::fs::remove_file(&socket).unwrap();
    assert_eq!(admit(&known, &installed, &socket).await.unwrap_err(), gone);
    drop((held, accepted));
}

/// A root that registers nothing still refuses a stranger on the socket of a packaged module (this test process is the stranger).
#[tokio::test]
async fn the_default_of_a_build_checks_the_module_services() {
    let dir = tempfile::tempdir().unwrap();
    let installed = dir.path().join("service");
    std::fs::write(&installed, "").unwrap();
    let socket = dir.path().join("s");
    let _listening = tokio::net::UnixListener::bind(&socket).unwrap();
    let known = planning(dir.path(), true);
    let check = crate::Registered::default().services;
    let refused = cause(OUTDATED, "planning", "other-program");
    assert_eq!(
        check.admit(&known, &installed, &socket).await.unwrap_err(),
        refused.clone()
    );
    assert_eq!(
        check
            .renew(&known, &installed, &socket, Duration::from_secs(1))
            .await
            .unwrap_err(),
        refused
    );
}

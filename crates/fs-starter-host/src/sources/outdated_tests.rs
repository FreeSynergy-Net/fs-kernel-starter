//! The decision over made-up facts: which listening process stays, which is ended, which is never touched.
//!
//! Pattern: Table test (one row per kind of process).

use fs_rpc::{Image, Own, Peer};

use super::OUTDATED;
use super::linux::{Act, act};
use crate::holder::{Seen, judge};
use crate::sources::service::UNREACHABLE;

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
    let other = Act::Refuse(OUTDATED, "other-program");
    let foreign = || Act::Refuse(UNREACHABLE, "foreign-user");
    for (seen, packaged, done) in [
        (Seen::Current, true, Act::Use),
        (Seen::Current, false, Act::Use),
        (Seen::Replaced, true, Act::End),
        (Seen::Replaced, false, Act::End),
        (Seen::Stranger, false, Act::Use),
        (Seen::Stranger, true, other),
        (Seen::ForeignUser, true, foreign()),
        (Seen::ForeignUser, false, foreign()),
    ] {
        assert_eq!(act(&seen, packaged), done, "{seen:?} packaged={packaged}");
    }
}

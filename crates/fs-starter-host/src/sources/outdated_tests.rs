//! The decision over made-up facts: which listening process stays, which is ended, which is never touched.
//!
//! Pattern: Table test (one row per kind of process).

use fs_rpc::{Image, Own, Peer};

use super::linux::{Seen, judge};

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

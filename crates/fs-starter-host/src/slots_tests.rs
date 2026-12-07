//! The walk over the places, over made-up holders.
//!
//! Pattern: Table test (one row per line-up of holders).

use super::{FOREIGN, FULL, Found, Step, walk};

/// One made-up place: `f` free, `r` a window of a replaced file, `x` a process of another user, `h` any other window (current,
/// stranger).
fn run(places: &str) -> Result<Step<()>, String> {
    walk(|k| {
        Ok(match places.chars().nth(usize::from(k) - 1) {
            Some('r') => Found::Replaced,
            Some('h') => Found::Held,
            Some('x') => Found::Foreign,
            _ => Found::Free(()),
        })
    })
}

#[test]
fn a_replaced_window_is_passed_by_and_everything_else_is_as_before() {
    for (places, end) in [
        ("f", Ok(Step::Take(1, ()))),
        ("h", Ok(Step::HandOver(1))),
        ("rf", Ok(Step::Take(2, ()))),
        ("rh", Ok(Step::HandOver(2))),
        ("rrh", Ok(Step::HandOver(3))),
        ("hr", Ok(Step::HandOver(1))),
        ("rrrrrrrrr", Err(FULL.to_owned())),
    ] {
        assert_eq!(run(places), end, "{places}");
    }
}

#[test]
fn a_process_of_another_user_ends_the_walk_with_a_refusal() {
    for (places, end) in [
        ("x", Err(FOREIGN.to_owned())),
        ("xf", Err(FOREIGN.to_owned())),
        ("rxh", Err(FOREIGN.to_owned())),
        ("hx", Ok(Step::HandOver(1))),
    ] {
        assert_eq!(run(places), end, "{places}");
    }
}

/// Faked: the facts about both processes (the judge's input); no process of a second user runs. The judge, the mapping to a
/// finding and the walk are the real ones.
#[cfg(target_os = "linux")]
#[test]
fn facts_naming_another_user_are_refused() {
    use fs_rpc::{Image, Own, Peer};

    let file = Image {
        dev: 1,
        ino: 2,
        path: "/usr/bin/fs-starter".to_owned(),
    };
    let own = Own {
        pid: 100,
        uid: 1000,
        exe: file.clone(),
    };
    // another user, and the facts of socket and `/proc` not agreeing
    for uid in [1001, u32::MAX] {
        let peer = Peer {
            pid: 200,
            uid,
            start: Some(1),
            exe: Some(file.clone()),
        };
        let mut looked = 0;
        let end: Result<Step<()>, String> = walk(|_| {
            looked += 1;
            Ok(super::found(Some(&peer), &own))
        });
        assert_eq!((end, looked), (Err(FOREIGN.to_owned()), 1), "{uid}");
    }
}

/// `hidepid`: `/proc` hides the process of another user, so there are no facts. The walk cannot tell: the place counts as held
/// and the start goes to the hand-over, it does not get [`FOREIGN`] here.
#[cfg(target_os = "linux")]
#[test]
fn without_facts_from_proc_the_place_counts_as_held() {
    let own = fs_rpc::Own {
        pid: 100,
        uid: 1000,
        exe: fs_rpc::Image {
            dev: 1,
            ino: 2,
            path: "/usr/bin/fs-starter".to_owned(),
        },
    };
    assert_eq!(
        walk::<()>(|_| Ok(super::found(None, &own))),
        Ok(Step::HandOver(1))
    );
}

#[test]
fn an_error_at_a_place_ends_the_walk() {
    let end: Result<Step<()>, String> = walk(|_| Err("no".to_owned()));
    assert_eq!(end, Err("no".to_owned()));
}

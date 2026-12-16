//! Security: the conformance rule of the kind `Profile` - person · run of a person · run of a bot · bot, for every write.
//!
//! Pattern: Conformance test (one table of commands, one table of senders).

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use fs_interfaces::module::{Context, Refusal};
use fs_settings::ProfileStore;
use tokio::runtime::Builder;

#[path = "support/profiles.rs"]
mod support;
use support::{World, person, run, stored, strangers, world};

type Write = fn(&ProfileStore, &Context) -> Result<(), Refusal>;

fn wait<T>(f: impl Future<Output = T>) -> T {
    Builder::new_current_thread().build().unwrap().block_on(f)
}

/// Every write command, on a world where a person's call would succeed.
const WRITES: [(&str, Write); 9] = [
    ("profile.create", |s, who| {
        wait(s.create(who, "run", run("new", &["task.claim"])))
    }),
    ("profile.update", |s, who| {
        wait(s.update(who, "run", run("mine", &["task.done"])))
    }),
    ("value.set", |s, who| {
        wait(s.set_value(who, "run", "mine", "command", &["task.done"]))
    }),
    ("import", |s, who| {
        wait(s.import(who, "run", vec![run("mine", &["task.done"])]))
    }),
    ("restore", |s, who| wait(s.restore(who, "run", "gone"))),
    ("revert", |s, who| wait(s.revert(who, "run", "mine"))),
    ("profile.delete", |s, who| {
        wait(s.delete(who, "run", "mine"))
    }),
    ("profile.rename", |s, who| {
        wait(s.rename(who, "run", "mine", "other"))
    }),
    ("profile.lock", |s, who| {
        wait(s.lock(who, "run", "mine", Some("house rule")))
    }),
];

/// `mine` with an earlier content, and the deleted `gone`.
fn prepared() -> World {
    let w = world(Vec::new());
    let me = person();
    wait(w.store.create(&me, "run", run("mine", &["task.claim"]))).unwrap();
    wait(w.store.update(&me, "run", run("mine", &["task.list"]))).unwrap();
    wait(w.store.create(&me, "run", run("gone", &["task.claim"]))).unwrap();
    wait(w.store.delete(&me, "run", "gone")).unwrap();
    w
}

#[test]
fn security_only_a_person_outside_a_run_writes() {
    for (command, write) in WRITES {
        let w = prepared();
        let before = stored(&w);
        for (sender, who) in strangers("mine") {
            let refused = write(&w.store, &who).unwrap_err();
            assert_eq!(refused.status().code(), 403, "{command} by {sender}");
            assert_eq!(
                stored(&w),
                before,
                "{command} by {sender} changed something"
            );
        }
        // no lock was left behind by a stranger: the person's own call goes through
        write(&w.store, &person()).unwrap_or_else(|r| panic!("{command}: {}", r.detail()));
    }
}

#[test]
fn security_the_refusal_comes_before_anything_is_read() {
    let w = prepared();
    w.source
        .broken
        .store(true, std::sync::atomic::Ordering::SeqCst);
    for (command, write) in WRITES {
        for (sender, who) in strangers("mine") {
            let refused = write(&w.store, &who).unwrap_err();
            assert_eq!(refused.status().code(), 403, "{command} by {sender}");
        }
    }
}

#[test]
fn security_a_locked_profile_is_not_written_even_by_a_person() {
    let w = prepared();
    wait(w.store.lock(&person(), "run", "mine", Some("house rule"))).unwrap();
    let before = stored(&w);
    for (command, write) in &WRITES[1..4] {
        assert_eq!(
            write(&w.store, &person()).unwrap_err().status().code(),
            403,
            "{command}"
        );
    }
    assert!(wait(w.store.delete(&person(), "run", "MINE")).is_err());
    assert_eq!(stored(&w), before);
}

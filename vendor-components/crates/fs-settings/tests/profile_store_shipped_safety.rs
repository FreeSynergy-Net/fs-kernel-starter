//! Security: the six acceptance tests of shipped and unavailable profiles, and the subjects' checks.
//!
//! Pattern: Conformance test (one test per acceptance rule).

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::sync::atomic::Ordering;

use fs_interfaces::module::Value;
use fs_interfaces::object::{Node, Permits, ProfileRef};
use fs_settings::{PROFILE_KIND, ProfileRecords, ReportCause};

#[path = "support/profiles.rs"]
mod support;
use support::{World, person, run, stored, strangers, world};

fn sealed() -> Node {
    run("sealed", &["capture.read"])
}

fn shipped_world() -> World {
    world(vec![sealed()])
}

fn name(n: &str) -> ProfileRef {
    ProfileRef::named(n).unwrap()
}

/// (1) shipped is listed beside stored, not copied.
#[tokio::test]
async fn security_shipped_is_listed_beside_stored_and_not_copied() {
    let w = shipped_world();
    w.store
        .create(&person(), "run", run("mine", &["task.claim"]))
        .await
        .unwrap();
    let offered = w.store.offered("run").await.unwrap();
    assert_eq!(offered.shipped, vec![sealed()]);
    assert_eq!(offered.stored.len(), 1);
    assert_eq!(stored(&w).len(), 1, "nothing was copied into the records");
}

/// (2) every write under a shipped name is refused, whatever the case of the letters.
#[tokio::test]
async fn security_no_write_under_a_shipped_name() {
    let w = shipped_world();
    let me = person();
    let s = &w.store;
    for n in ["sealed", "SEALED"] {
        let node = || run(n, &["task.done"]);
        let all = [
            s.create(&me, "run", node()).await,
            s.update(&me, "run", node()).await,
            s.set_value(&me, "run", n, "command", &["task.done"]).await,
            s.import(&me, "run", vec![run("ok", &[]), node()]).await,
            s.restore(&me, "run", n).await,
            s.revert(&me, "run", n).await,
            s.delete(&me, "run", n).await,
        ];
        for result in all {
            assert_eq!(result.unwrap_err().status().code(), 403, "{n}");
        }
    }
    s.create(&me, "run", run("mine", &[])).await.unwrap();
    assert!(s.rename(&me, "run", "mine", "Sealed").await.is_err());
    assert_eq!(stored(&w).len(), 1, "the import kept nothing");
}

/// (3) shipped unreadable: no profile of the subject, no write, and it is said.
#[tokio::test]
async fn security_unreadable_shipped_closes_the_whole_subject() {
    let w = shipped_world();
    let me = person();
    w.store
        .create(&me, "run", run("mine", &["task.claim"]))
        .await
        .unwrap();
    w.source.broken.store(true, Ordering::SeqCst);
    let said = w.store.offered("run").await.unwrap_err();
    assert_eq!(said.status().code(), 503);
    assert!(said.detail().contains("shipped"), "{}", said.detail());
    assert!(w.store.profile("run", "mine").await.is_err());
    assert!(w.store.permit(&name("mine")).await.is_err());
    let writes = [
        w.store.create(&me, "run", run("new", &[])).await,
        w.store.update(&me, "run", run("mine", &[])).await,
        w.store.delete(&me, "run", "mine").await,
        w.store.import(&me, "run", Vec::new()).await,
    ];
    for result in writes {
        assert_eq!(result.unwrap_err().status().code(), 503);
    }
    assert_eq!(stored(&w).len(), 1);
    assert!(
        w.store.offered("settings").await.is_ok(),
        "only that subject"
    );
}

/// (4) an older stored record with a shipped name: shipped wins, the stored one is reported and can be renamed.
#[tokio::test]
async fn security_shipped_wins_over_an_older_stored_record() {
    let w = shipped_world();
    let old = run("Sealed", &["task.delete"]);
    w.records.put("run", old).unwrap();
    let offered = w.store.offered("run").await.unwrap();
    assert_eq!(offered.stored.len(), 0);
    assert_eq!(offered.reports[0].cause, ReportCause::Shadowed);
    assert!(ProfileRef::named("Sealed").is_err());
    let permit = w.store.permit(&name("sealed")).await.unwrap();
    assert!(permit.lists("capture.read") && !permit.lists("task.delete"));
    assert_eq!(w.store.profile("run", "Sealed").await.unwrap(), sealed());
    w.store
        .rename(&person(), "run", "Sealed", "kept")
        .await
        .unwrap();
    assert_eq!(w.store.offered("run").await.unwrap().reports.len(), 0);
    assert!(
        w.store
            .permit(&name("kept"))
            .await
            .unwrap()
            .lists("task.delete")
    );
}

/// (5) a shipped profile that fails the check is not offered and is named; nothing stands in for it.
#[tokio::test]
async fn security_a_failing_shipped_profile_is_not_offered_and_named() {
    let w = world(vec![run("broad", &["profile.update"])]);
    w.records.put("run", run("broad", &["task.claim"])).unwrap();
    let offered = w.store.offered("run").await.unwrap();
    assert!(offered.shipped.is_empty() && offered.stored.is_empty());
    assert!(
        offered
            .reports
            .iter()
            .any(|r| r.name == "broad" && r.cause == ReportCause::ShippedInvalid)
    );
    assert!(w.store.permit(&name("broad")).await.is_err());
}

/// (6) a run under a shipped profile cannot write the source of the shipped profiles through the store.
#[tokio::test]
async fn security_a_run_under_a_shipped_profile_does_not_reach_its_source() {
    let w = shipped_world();
    for (sender, who) in strangers("sealed") {
        let writes = [
            w.store
                .update(&who, "run", run("sealed", &["task.done"]))
                .await,
            w.store
                .set_value(&who, "run", "sealed", "command", &["task.done"])
                .await,
            w.store.import(&who, "run", vec![sealed()]).await,
        ];
        for result in writes {
            assert_eq!(result.unwrap_err().status().code(), 403, "{sender}");
        }
    }
    assert_eq!(*w.source.nodes.lock().unwrap(), vec![sealed()]);
}

#[tokio::test]
async fn security_the_run_subject_refuses_what_it_does_not_understand() {
    let w = shipped_world();
    let with = |path: &str, text: &str| {
        let mut node = run("p", &[]);
        node.values.push(Value::new(path, text));
        node
    };
    let mut bound = run("p", &[]);
    let mut condition = Node::new("run.sealed", "");
    condition.role = "where".into();
    condition.values = vec![Value::new("about.run", "other")];
    bound.children = vec![condition];
    let bad = [
        with("command", "task.*"),
        with("command", "profile.update"),
        with("command", "Task.Claim"),
        with("command", "task..claim"),
        with("budget.steps", "9"),
        with("budget.seconds", "-1"),
        with("rights", "all"),
        bound,
        run(" padded", &[]),
        run(&"x".repeat(65), &[]),
        run("line\nbreak", &[]),
        run("Mine", &[]),
    ];
    for node in bad {
        let refused = w.store.create(&person(), "run", node.clone()).await;
        assert!(refused.is_err(), "{node:?}");
    }
    assert_eq!(stored(&w).len(), 0);
    assert!(w.store.permit(&name("unknown")).await.is_err());
}

#[tokio::test]
async fn security_the_settings_subject_checks_every_value() {
    let w = shipped_world();
    let one = |path: &str, text: &str| {
        let mut node = Node::new(PROFILE_KIND, "talk");
        node.values = vec![Value::new(path, text)];
        node
    };
    for bad in [
        one("fs.look.style", "loud"),
        one("fs.nobody.x", "1"),
        one("nonsense", "1"),
    ] {
        assert!(w.store.create(&person(), "settings", bad).await.is_err());
    }
    let good = one("fs.look.style", "calm");
    w.store.create(&person(), "settings", good).await.unwrap();
    assert!(
        w.store
            .create(&person(), "tests", run("q", &[]))
            .await
            .is_err()
    );
}

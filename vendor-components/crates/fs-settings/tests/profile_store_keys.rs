//! Security: the name of a stored profile is its key (`ProfileRef`), and what happens to older records.
//!
//! Pattern: Conformance test (one test per acceptance rule).

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use fs_interfaces::object::{Permits, ProfileRef};
use fs_settings::{ProfileRecords, ReportCause};

#[path = "support/profiles.rs"]
#[allow(dead_code)] // the shared fixtures serve several test files
mod support;
use support::{person, run, stored, world};

const NO_KEYS: [&str; 3] = ["Mine", "a b", "büro"];

#[tokio::test]
async fn security_create_and_import_refuse_a_name_that_is_no_key() {
    let w = world(Vec::new());
    let me = person();
    for n in NO_KEYS {
        let created = w.store.create(&me, "run", run(n, &[])).await;
        assert_eq!(created.unwrap_err().status().code(), 400, "{n}");
        let both = vec![run("ok", &[]), run(n, &[])];
        let imported = w.store.import(&me, "run", both).await;
        assert_eq!(imported.unwrap_err().status().code(), 400, "{n}");
    }
    assert_eq!(stored(&w).len(), 0, "the import kept nothing");
}

#[tokio::test]
async fn security_an_older_record_is_not_used_until_a_person_renames_it() {
    let w = world(Vec::new());
    let me = person();
    let old = "Alt Büro";
    w.records.put("run", run(old, &["task.claim"])).unwrap();
    let offered = w.store.offered("run").await.unwrap();
    assert_eq!(offered.stored.len(), 0);
    assert_eq!(offered.reports[0].cause, ReportCause::StoredInvalid);
    assert!(ProfileRef::named(old).is_err());
    assert!(w.store.profile("run", old).await.is_err());
    let refused = w.store.rename(&me, "run", old, "Kept").await;
    assert_eq!(refused.unwrap_err().status().code(), 400);
    w.store.rename(&me, "run", old, "alt-buero").await.unwrap();
    let offered = w.store.offered("run").await.unwrap();
    assert_eq!((offered.stored.len(), offered.reports.len()), (1, 0));
    let key = ProfileRef::named("alt-buero").unwrap();
    assert!(w.store.permit(&key).await.unwrap().lists("task.claim"));
}

#[tokio::test]
async fn security_an_older_record_can_be_deleted() {
    let w = world(Vec::new());
    w.records.put("run", run("Alt Büro", &[])).unwrap();
    w.store.delete(&person(), "run", "Alt Büro").await.unwrap();
    assert_eq!(stored(&w).len(), 0);
}

#[tokio::test]
async fn security_a_shipped_name_that_is_no_key_is_not_offered() {
    let w = world(vec![run("Sealed", &["capture.read"])]);
    let offered = w.store.offered("run").await.unwrap();
    assert_eq!(offered.shipped.len(), 0);
    assert_eq!(offered.reports[0].cause, ReportCause::ShippedInvalid);
    assert!(w.store.profile("run", "sealed").await.is_err());
}

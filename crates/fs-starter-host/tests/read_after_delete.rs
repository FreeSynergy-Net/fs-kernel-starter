//! A read after a delete does not fail as a whole: the window scope of a source that FOLLOWS a choice is the record that was just deleted,
//! so the module refuses that scope (`form-source-unknown-scope`). For the first source that is a problem of ITS source, never an `Err`
//! of the whole read (else `FormRecords::commit` keeps the old forms and the deleted record stays on screen); the other source is read.
//! The service is the fake module as a process (its scope `gone` is a record that was deleted), over the real RPC connection.
//!
//! Pattern: Adapter test (`read_pages` over the wire of a service).
#![cfg(unix)]

mod support;
use fs_starter_host::sources::declared::parse_entries;
use fs_starter_host::sources::entries::{Wanted, select};
use fs_starter_host::sources::{Limits, pages::read_pages};
use support::install::GOOD_FORMS;
use support::module::{connect, start_fake};
use tokio::task::LocalSet;

fn want(n: u32, data_type: &str, scope: &str) -> Wanted {
    Wanted {
        n,
        data_type: data_type.into(),
        scope: scope.into(),
        forms: Vec::new(),
    }
}

#[tokio::test(flavor = "current_thread")]
async fn the_read_after_a_delete_must_not_fail_as_a_whole_while_the_window_scope_is_the_gone_record()
 {
    let run = tempfile::Builder::new().prefix("rd").tempdir().unwrap();
    let (_child, socket) = start_fake(run.path(), "");
    LocalSet::new()
        .run_until(async {
            let connection = connect(&socket).await;
            let source = &connection.client;
            let entries = parse_entries(GOOD_FORMS).unwrap();
            let mut wires =
                select(&entries, &[want(1, "Group", "home"), want(2, "Member", "")]).wires;
            // source 1 follows the choice of the page (`scope = "selected-list"`), as `connect` marks it
            for w in wires.iter_mut().filter(|w| w.source == 1) {
                w.follows = true;
            }
            let before = read_pages(source, "fake", &wires, &Limits::default()).await;
            assert!(
                before.is_ok(),
                "before the delete the read works: {before:?}"
            );

            // the delete: the chosen record is gone, the window scope still names it
            for w in wires.iter_mut().filter(|w| w.source == 1) {
                w.scope = "gone".into();
            }
            let after = read_pages(source, "fake", &wires, &Limits::default()).await;
            assert!(
                after.is_ok(),
                "the whole reload fails, the window keeps the old forms: {after:?}"
            );

            // the first source is a problem of ITS source (unknown scope); the other source comes
            let after = after.unwrap();
            assert!(!after.problems.is_empty(), "the first source is a problem");
            for (source, code) in &after.problems {
                assert_eq!(*source, 1);
                assert_eq!(code.code, "form-source-unknown-scope");
            }
            assert!(
                after.forms.iter().any(|f| f.source == 2),
                "the second source is read"
            );
            assert!(
                after.forms.iter().all(|f| f.source != 1),
                "the gone record's source reads nothing"
            );
        })
        .await;
}

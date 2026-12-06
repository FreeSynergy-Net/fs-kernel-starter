//! Reproduction (diagnosis c2, 03.12.2026): after `board.delete` the reload that `FormRecords::commit` does through `ModuleWriter::reload`
//! reads EVERY wire with the scope the window still has: the cards source (source 1) stays on the board that is now gone. Planning refuses
//! `form-source-unknown-scope`; `read_pages` makes that a problem only for sources >= 2, for source 1 it is an `Err` of the WHOLE read,
//! so `commit` keeps the OLD forms (the deleted board stays in the select, the card stays on the board).
//!
//! RED = the bug: the read after the delete fails as a whole although the board list (source 2) is readable.
#![cfg(unix)]

mod support;
use fs_interfaces::formsource_capnp::form_source;
use fs_interfaces::tasks_capnp::tasks;
use fs_starter_host::sources::declared::parse_entries;
use fs_starter_host::sources::entries::{Wanted, select};
use fs_starter_host::sources::{Limits, pages::read_pages};
use fs_tasks_core::Task;
use support::module::invoke;
use support::planning::serve;
use tokio::task::LocalSet;

const FORMS: &str = include_str!("../../../tests/data/planning-main-7db66a33/catalog/forms.json");

/// The id of the board whose label is `name`.
async fn board_id(source: &form_source::Client, name: &str) -> String {
    let mut request = source.page_request();
    {
        let mut p = request.get();
        p.set_form("rows@1.0.0");
        p.set_scope("boards");
        p.set_limit(100);
    }
    let answer = request.send().promise.await.expect("boards page");
    let records = answer
        .get()
        .unwrap()
        .get_page()
        .unwrap()
        .get_records()
        .unwrap();
    for r in records {
        let said = r.get_values().unwrap().iter().any(|v| {
            v.get_text()
                .ok()
                .and_then(|t| t.to_str().ok().map(|t| t == name))
                .unwrap_or(false)
        });
        if said {
            return r.get_id().unwrap().to_string().unwrap();
        }
    }
    panic!("no board {name}");
}

#[tokio::test(flavor = "current_thread")]
async fn the_read_after_a_board_delete_must_not_fail_as_a_whole_while_the_window_scope_is_the_gone_board()
 {
    let dir = tempfile::Builder::new().prefix("c2").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let tasks = fs_rpc::connect::<tasks::Client>(&socket).await.unwrap();
            let boards = tasks.client.boards_request().send().pipeline.get_boards();
            for name in ["home", "work"] {
                let mut create = boards.create_request();
                create.get().set_name(name);
                create.send().promise.await.unwrap();
            }
            let items = tasks.client.items_request().send().pipeline.get_items();
            let mut add = items.create_request();
            add.get()
                .set_jscalendar(Task::new("Card1").to_value().to_string().as_str());
            add.send().promise.await.unwrap();

            // the window scope after "Work" was chosen: the board IRI (here the name; planning resolves both the same way)
            let entries = parse_entries(FORMS).unwrap();
            let want = |n: u32, t: &str, s: &str| Wanted {
                n,
                data_type: t.into(),
                scope: s.into(),
                forms: Vec::new(),
            };
            let mut wires = select(
                &entries,
                &[want(1, "Task", "work"), want(2, "Lane", "boards")],
            )
            .wires;
            // source 1 follows the choice of the board (`scope = "selected-list"`), as `connect` marks it
            for w in wires.iter_mut().filter(|w| w.source == 1) {
                w.follows = true;
            }
            let before = read_pages(&source.client, "planning", &wires, &Limits::default()).await;
            assert!(
                before.is_ok(),
                "before the delete the read works: {before:?}"
            );

            // delete the board "work" (as the menu Board > Delete does: `board.delete record=<iri>`)
            let id = board_id(&source.client, "work").await;
            let (failed, why, _) = invoke(&source.client, "board.delete", &id, &[])
                .await
                .unwrap();
            eprintln!("board.delete {id}: failed={failed} {why}");
            let deleted = !failed;
            assert!(deleted, "board.delete was accepted");

            // the reload of the writer: the same wires, the scope is still the gone board
            let after = read_pages(&source.client, "planning", &wires, &Limits::default()).await;
            eprintln!(
                "read after delete: {:?}",
                after.as_ref().map(|p| p.forms.len())
            );
            assert!(
                after.is_ok(),
                "RED = BUG: the whole reload fails, the window keeps the old forms: {after:?}"
            );

            // the cards source is a problem of ITS source (1, unknown-scope); the board list (source 2) comes, without the gone board
            let after = after.unwrap();
            assert!(!after.problems.is_empty(), "the cards source is a problem");
            // (one per wire of source 1: the cards form and the rows form of the same source)
            for (source, code) in &after.problems {
                assert_eq!(*source, 1);
                assert_eq!(code.code, "form-source-unknown-scope");
            }
            let list = after
                .forms
                .iter()
                .find(|f| f.source == 2)
                .expect("the board list is read");
            let names: Vec<String> = list
                .rows
                .iter()
                .flat_map(|r| {
                    r.values
                        .iter()
                        .flat_map(|(_, v)| v.iter().map(|t| t.text.clone()))
                })
                .collect();
            assert!(names.iter().any(|n| n == "home"), "home stays: {names:?}");
            assert!(
                !names.iter().any(|n| n == "work"),
                "work is gone: {names:?}"
            );
        })
        .await;
}

//! The contract `module_v1` against the fake module as a PROCESS (Huelle around `FakeSource`), over the real RPC connection of the host:
//! the suite `fs_kernel_module::conformance` (13 rules of level 1), the decoding of a refusal as a problem `form-source-<kind>` (`WP4a`), and the
//! border modes of the process, which must keep their meaning next to the strict contract. Every system (socket or pipe through `fs_rpc::default_socket`).

mod support;
use fs_kernel_module::FakeSource;
use fs_kernel_module::conformance::run_conformance;
use fs_rpc::Problem;
use support::module::{FakeFixture, assert_skips_by_design, connect, invoke, start_fake};
use tokio::task::LocalSet;

fn runtime() -> tempfile::TempDir {
    tempfile::Builder::new().prefix("fm").tempdir().unwrap()
}

#[tokio::test(flavor = "current_thread")]
async fn the_suite_passes_on_the_fake_process_over_the_rpc_connection() {
    let run = runtime();
    let (_child, socket) = start_fake(run.path(), "");
    LocalSet::new()
        .run_until(async {
            let connection = connect(&socket).await;
            let client = connection.client.clone();
            let other = connect(&socket).await;
            let second = Some(other.client.clone());
            let report = run_conformance(&FakeFixture(client, second)).await;
            assert!(report.failures().is_empty(), "{:#?}", report.failures());
            // skipped by design (the suite says so): the locked set command, no image field, no way to black out a change, and
            // the rows of 0.6.0 for what this fake does not declare (a filter, a tree, function sets; people-only commands: `assert_skips_by_design`)
            let by_design = [
                "9 card.clear",
                "20 blob",
                "L2-9 gone",
                "W1-W10 ",
                "TC1-TC6 ",
                // fs-module 0.8: narrowToAi is an opt-in of the service, this one does not declare it
                "NA1-NA5 ",
                "23 function sets",
                // fs-module 0.6.3: the type of a source is an opt-in of the service, this one does not claim it
                "T3 source type",
            ];
            assert_skips_by_design(&FakeSource::commands(), report.skipped(), &by_design);
            assert!(report.checked() > 30, "{}", report.checked());
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_refusal_of_the_process_decodes_as_a_problem_with_its_kind_and_status() {
    let run = runtime();
    let (_child, socket) = start_fake(run.path(), "");
    LocalSet::new()
        .run_until(async {
            let connection = connect(&socket).await;
            let client = connection.client.clone();
            let mut request = client.page_request();
            request.get().set_form("no-such-form@1.0.0");
            let error = request.send().promise.await.map(|_| ()).unwrap_err();
            let problem = Problem::from_error(&error).expect("a problem, not a bare text");
            assert_eq!(problem.problem_type, "form-source-unknown-form");
            assert_eq!(problem.status, 404);
            // a form of the right name but a major the service does not have is the same refusal
            let mut request = client.page_request();
            request.get().set_form("cards-in-columns@9.0.0");
            let error = request.send().promise.await.map(|_| ()).unwrap_err();
            let problem = Problem::from_error(&error).expect("a problem");
            assert_eq!(problem.problem_type, "form-source-unknown-form");
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn invoke_is_no_longer_yes_to_everything() {
    let run = runtime();
    let (_child, socket) = start_fake(run.path(), "");
    LocalSet::new()
        .run_until(async {
            let connection = connect(&socket).await;
            let c = connection.client.clone();
            let (failed, kind, _) = invoke(&c, "card.fly", "c1", &[]).await.unwrap();
            assert!(failed && kind == "form-source-unknown-command", "{kind}");
            let (failed, kind, _) = invoke(&c, "card.move", "c1", &[]).await.unwrap();
            assert!(failed && kind == "form-source-bad-arguments", "{kind}");
            let (failed, kind, _) = invoke(&c, "card.move", "c3", &[("column", "todo")])
                .await
                .unwrap();
            assert!(failed && kind == "form-source-forbidden", "{kind}");
            let (failed, kind, record) = invoke(&c, "card.move", "c1", &[("column", "done")])
                .await
                .unwrap();
            assert!(
                !failed && kind.is_empty() && record == "c1",
                "{kind} {record}"
            );
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn the_border_modes_still_break_their_one_rule() {
    // `real` says another provider, `level` another level: exactly the rule 1 of the suite turns red, nothing else changes
    for (mode, rule) in [("real", "1 "), ("level", "1 ")] {
        let run = runtime();
        let (_child, socket) = start_fake(run.path(), mode);
        LocalSet::new()
            .run_until(async {
                let connection = connect(&socket).await;
                let client = connection.client.clone();
                let other = connect(&socket).await;
                let second = Some(other.client.clone());
                let report = run_conformance(&FakeFixture(client, second)).await;
                assert!(
                    report.failures().iter().any(|f| f.starts_with(rule)),
                    "{mode}: {:#?}",
                    report.failures()
                );
            })
            .await;
    }
}

/// The heartbeat the host asks (`fs_rpc::ask_beat`, ADR 0104) answers on every system: a Unix socket or a Windows pipe `<pipe>.beat`.
#[tokio::test(flavor = "current_thread")]
async fn the_heartbeat_of_the_fake_answers_on_every_system() {
    let run = runtime();
    let (_child, socket) = start_fake(run.path(), "");
    let _connection = LocalSet::new().run_until(connect(&socket)).await; // the service is up
    let pulse = fs_rpc::ask_beat(&socket, std::time::Duration::from_secs(5)).await;
    assert!(pulse.is_ok(), "{pulse:?}");
}

/// A service that does not run the heartbeat (`FAKE_MODE=nobeat`) is not believed: nobody answers, and never `Unsupported` (that is for a
/// system with neither socket nor pipe).
#[tokio::test(flavor = "current_thread")]
async fn a_service_without_a_heartbeat_gets_no_answer_never_a_silent_ok() {
    let run = runtime();
    let (_child, socket) = start_fake(run.path(), "nobeat");
    let _connection = LocalSet::new().run_until(connect(&socket)).await;
    let pulse = fs_rpc::ask_beat(&socket, std::time::Duration::from_secs(2)).await;
    assert!(
        matches!(pulse, Err(fs_rpc::BeatError::NoAnswer)),
        "{pulse:?}"
    );
}

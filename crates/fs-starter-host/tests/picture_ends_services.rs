//! A `--picture` run of the host binary ends the service it started, although the drawn window may keep the records alive.
//!
//! Mutant: the host without `end_what_it_started` after the window = red (the socket stays).

mod support;
use support::install::{GOOD_FORMS, Install, Service, groups};
use support::{skip_or_fail, text};

#[test]
fn a_picture_run_leaves_no_service_behind() {
    let i = Install::new();
    i.module("groups", "0.1.0", GOOD_FORMS, &Service::Fake);
    let own = tempfile::tempdir().unwrap();
    let picture = own.path().join("w.png");
    // a minute without a connection: only the host can end the service within this test
    let out = i.run(
        &[
            "--description",
            &groups(),
            "--picture",
            picture.to_str().unwrap(),
        ],
        "light",
        &[("FAKE_IDLE_MS", "60000")],
    );
    let said = text(&out.stderr);
    if out.status.code() != Some(0) {
        skip_or_fail(&said);
        return;
    }
    assert!(said.contains("read module=groups"), "{said}");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while i.started("groups") && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(!i.started("groups"), "the service still stands: {said}");
}

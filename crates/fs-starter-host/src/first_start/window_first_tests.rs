//! Proves, over the REAL person module (linked in, its own empty store) and the real `StarterSources`, that `first_act` itself hands out
//! the first act on a real window of the person seat when `me` holds no record, with no `host-notice-data-contract` line (the bug of
//! 0.0.26: a bare module name where a need is required), and hands out nothing on every other start.
//!
//! Pattern: Scenario test (given an empty `me`, when the window starts, then the person is asked and nothing is refused).
#![cfg(all(feature = "linked", unix))]

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use fs_forms_run::Config;
use fs_kernel_interfaces::object::LinkPlan;
use fs_starter::SystemPlaces;

use super::fakes::FakeDoor;
use super::names::PERSON_MODULE;
use super::outcome::Outcome;
use super::report::Report;
use super::rule::{Run, Seat};
use super::waiting::{Started, Waiting};
use super::window_act::{act_over, first_act, person_records};
use crate::Registered;
use crate::sources::{Limits, LinkedModules, ModuleSource, StarterSources};

/// A host whose only module is the real person service over the folder `data` (the same set-up as `tests/expect_person.rs`).
fn host(data: &std::path::Path) -> Arc<StarterSources> {
    let (data, none) = (data.to_path_buf(), data.join("no-system"));
    let linked = LinkedModules::new(PERSON_MODULE, move |key| data.join(key), {
        let mut all = fs_kernel_interfaces::object::Registry::new();
        all.register(fs_person_service::maker()).unwrap();
        all
    })
    .unwrap();
    let places = SystemPlaces::for_test(vec![none], 0);
    let modules = linked.modules(&places);
    Arc::new(
        StarterSources::new(modules, Limits::default())
            .registered(&Registered::default().linked(linked))
            .linked_by(LinkPlan::read("*=linked").unwrap()),
    )
}

#[test]
fn the_records_of_person_are_asked_for_by_name_and_nothing_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let sources = host(dir.path());
    let lines = Arc::new(Mutex::new(Vec::<String>::new()));
    let kept = Arc::clone(&lines);
    let records = person_records(&sources, move |l| {
        kept.lock().unwrap_or_else(PoisonError::into_inner).push(l);
    });
    assert!(
        records.is_ok(),
        "refused: {}",
        records.err().map(|c| format!("{c:?}")).unwrap_or_default()
    );
    let said = lines.lock().unwrap_or_else(PoisonError::into_inner);
    assert!(
        said.iter()
            .all(|l| !l.contains("host-notice-data-contract")),
        "{said:?}"
    );
}

/// The production road of `first_act` (`person_records` is the very function it hands to `act_over`) over the real sources, with the door
/// saying `me` is missing. HONEST SCOPE: the linked person births `me` itself (the hold names the OS user as its self caller), so
/// the door of the sources cannot be empty here; the door is a fake, the records and the need are real.
#[test]
fn an_empty_me_gives_the_first_act_over_the_real_records_of_person() {
    struct Nothing;
    impl Waiting for Nothing {
        fn start(&self) -> Vec<Started> {
            Vec::new()
        }
    }
    struct Quiet;
    impl Report for Quiet {
        fn report(&self, _: &Outcome) {}
    }
    let dir = tempfile::tempdir().unwrap();
    let sources = host(dir.path());
    let door = FakeDoor::empty();
    let waiting: Arc<dyn Waiting + Send + Sync> = Arc::new(Nothing);
    let said: Arc<dyn Report> = Arc::new(Quiet);
    let act = act_over(
        Seat::Person,
        Run::window(&Config::default()),
        &door,
        &waiting,
        &said,
        || person_records(&sources, |_| ()),
    );
    assert!(act.is_some(), "no first act: the plain window would open");
}

#[test]
fn no_other_seat_and_no_other_run_gets_a_first_act() {
    let dir = tempfile::tempdir().unwrap();
    let sources = host(dir.path());
    for seat in [Seat::Bot, Seat::Run, Seat::Unnamed] {
        assert!(first_act(seat, &sources, &Config::default()).is_none());
    }
    let flags = [
        Config {
            sample_data: true,
            ..Config::default()
        },
        Config {
            picture: Some((PathBuf::from("x.png"), (100, 100))),
            ..Config::default()
        },
        Config {
            steps: Some(PathBuf::from("steps.toml")),
            ..Config::default()
        },
    ];
    for c in &flags {
        assert!(first_act(Seat::Person, &sources, c).is_none());
    }
}

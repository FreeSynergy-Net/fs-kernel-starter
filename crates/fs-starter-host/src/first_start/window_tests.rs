//! Proves: the real window question opens the form `me` of person exactly once per run, never on a picture, steps, sample-data or
//! bot start, and that each end of the window (`Confirmed`, `Cancelled`, `Refused`) does what the rule says; nothing in these
//! objects can confirm the form.
//!
//! Pattern: Fake objects (an owner that keeps the request and hands its observer to the test; a report that keeps the findings).
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use fs_forms_run::{
    Coded, ModuleFormOpened, OpenFrontend, OpenModuleForm, OpenedFrontend, Outcome as WindowEnd,
    Placement, WindowId, WindowOpened, WindowOwner,
};

use super::door::Born;
use super::fakes::FakeDoor;
use super::outcome::Outcome;
use super::report::Report;
use super::rule::{Run, Seat};
use super::step::FirstStep;
use super::waiting::{Started, Waiting};
use super::window_form::MeWindow;

const REAL: Run = Run::Window {
    picture: false,
    steps: false,
    sample_data: false,
};

/// An owner that keeps every request of `open_module_form`; `refuse` makes it answer that code.
#[derive(Default)]
struct KeepOwner {
    asked: Mutex<Vec<OpenModuleForm>>,
    refuse: Option<&'static str>,
}

impl WindowOwner for KeepOwner {
    fn open(&self, _: OpenFrontend) -> Result<WindowOpened, Coded> {
        Err(Coded::new("unused"))
    }
    fn close(&self, _: &WindowId) -> Result<(), Coded> {
        Err(Coded::new("unused"))
    }
    fn place(&self, _: &WindowId, _: Placement) -> Result<(), Coded> {
        Err(Coded::new("unused"))
    }
    fn use_frontend(&self, _: &WindowId, _: &str) -> Result<(), Coded> {
        Err(Coded::new("unused"))
    }
    fn open_now(&self) -> Vec<OpenedFrontend> {
        Vec::new()
    }
    fn open_module_form(&self, req: OpenModuleForm) -> Result<ModuleFormOpened, Coded> {
        if let Some(code) = self.refuse {
            return Err(Coded::new(code));
        }
        let id = req.window_id();
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(req);
        Ok(ModuleFormOpened::new(id))
    }
}

impl KeepOwner {
    fn count(&self) -> usize {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    /// The window ends: the test plays the owner and tells the observer of the request.
    fn end(&self, end: &WindowEnd) {
        let asked = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        let req = asked.first().expect("a request");
        req.outcome.done(&req.window_id(), end.clone());
    }
}

#[derive(Default)]
struct Counting(AtomicU32);

impl Waiting for Counting {
    fn start(&self) -> Vec<Started> {
        self.0.fetch_add(1, Ordering::SeqCst);
        vec![Started {
            module: "catalog".to_owned(),
            up: Ok(()),
        }]
    }
}

#[derive(Default)]
struct Kept(Mutex<Vec<Outcome>>);

impl Report for Kept {
    fn report(&self, outcome: &Outcome) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(outcome.clone());
    }
}

struct Rig {
    owner: Arc<KeepOwner>,
    waiting: Arc<Counting>,
    said: Arc<Kept>,
    window: MeWindow,
}

fn rig(owner: KeepOwner) -> Rig {
    let (owner, waiting, said) = (
        Arc::new(owner),
        Arc::new(Counting::default()),
        Arc::new(Kept::default()),
    );
    let window = MeWindow::new(owner.clone(), waiting.clone(), said.clone());
    Rig {
        owner,
        waiting,
        said,
        window,
    }
}

fn run(rig: &Rig, seat: Seat, door: &FakeDoor, how: Run) -> Outcome {
    let idle = super::fakes::FakeWaiting::default();
    FirstStep {
        seat,
        door,
        waiting: &idle,
    }
    .run_window(how, &rig.window)
}

#[test]
fn the_form_me_of_person_is_requested_once_per_run() {
    let (rig, door) = (rig(KeepOwner::default()), FakeDoor::empty());
    assert_eq!(run(&rig, Seat::Person, &door, REAL), Outcome::Opened);
    assert_eq!(run(&rig, Seat::Person, &door, REAL), Outcome::Opened);
    assert_eq!(rig.owner.count(), 1);
    let asked = rig.owner.asked.lock().unwrap();
    assert_eq!(asked[0].provider.to_string(), "person");
    assert_eq!(asked[0].form.name, "me");
    assert_eq!((asked[0].form.major, asked[0].form.minor), (1, 0));
    assert_eq!(door.births.get(), 0, "the step never makes me itself");
}

#[test]
fn picture_steps_sample_data_and_bot_seats_never_open_it() {
    let door = FakeDoor::empty();
    let flags = [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ];
    for (picture, steps, sample_data) in flags {
        let rig = rig(KeepOwner::default());
        run(
            &rig,
            Seat::Person,
            &door,
            Run::Window {
                picture,
                steps,
                sample_data,
            },
        );
        assert_eq!(rig.owner.count(), 0, "{picture} {steps} {sample_data}");
    }
    for seat in [Seat::Bot, Seat::Run, Seat::Unnamed] {
        let rig = rig(KeepOwner::default());
        run(&rig, seat, &door, REAL);
        assert_eq!(rig.owner.count(), 0, "{seat:?}");
    }
    let rig = rig(KeepOwner::default());
    run(&rig, Seat::Person, &door, Run::CheckSystem);
    run(&rig, Seat::Person, &door, Run::MeCommand);
    assert_eq!(rig.owner.count(), 0);
}

#[test]
fn a_present_me_opens_nothing() {
    let (rig, door) = (rig(KeepOwner::default()), FakeDoor::empty());
    door.me.set(true);
    assert_eq!(run(&rig, Seat::Person, &door, REAL), Outcome::Present);
    assert_eq!(rig.owner.count(), 0);
}

#[test]
fn confirmed_starts_the_waiting_modules_once() {
    let (rig, door) = (rig(KeepOwner::default()), FakeDoor::empty());
    run(&rig, Seat::Person, &door, REAL);
    rig.owner.end(&WindowEnd::Confirmed);
    rig.owner.end(&WindowEnd::Confirmed);
    assert_eq!(rig.waiting.0.load(Ordering::SeqCst), 1);
    let said = rig.said.0.lock().unwrap();
    assert_eq!(said.len(), 1);
    assert!(matches!(&said[0], Outcome::Confirmed(m) if m.len() == 1));
    assert_eq!(said[0].lines()[0], "ok first-start-confirmed");
    assert_eq!(door.births.get(), 0, "the window made me, not the step");
}

#[test]
fn cancelled_starts_nothing_and_keeps_the_pending_line() {
    let (rig, door) = (rig(KeepOwner::default()), FakeDoor::empty());
    run(&rig, Seat::Person, &door, REAL);
    rig.owner.end(&WindowEnd::Cancelled);
    assert_eq!(rig.waiting.0.load(Ordering::SeqCst), 0);
    let said = rig.said.0.lock().unwrap();
    assert_eq!(
        said[0].lines(),
        ["yellow first-start-pending command=fs-starter me"]
    );
    drop(said);
    // the question is asked again only at the next window start: a new run, a new object
    assert_eq!(rig.owner.count(), 1);
}

#[test]
fn refused_says_its_code_and_starts_nothing() {
    let (rig, door) = (rig(KeepOwner::default()), FakeDoor::empty());
    run(&rig, Seat::Person, &door, REAL);
    rig.owner
        .end(&WindowEnd::Refused(Coded::new("form-source-forbidden")));
    assert_eq!(rig.waiting.0.load(Ordering::SeqCst), 0);
    let lines = rig.said.0.lock().unwrap()[0].lines();
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].starts_with("red first-start-failed")
            && lines[0].contains("form-source-forbidden"),
        "{lines:?}"
    );
}

#[test]
fn an_owner_that_cannot_open_the_form_gives_a_coded_line_and_no_modules() {
    let owner = KeepOwner {
        refuse: Some("host-notice-module-form-unsupported"),
        ..KeepOwner::default()
    };
    let (rig, door) = (rig(owner), FakeDoor::empty());
    let out = run(&rig, Seat::Person, &door, REAL);
    assert!(
        matches!(&out, Outcome::Unasked(c) if c.code == "host-notice-module-form-unsupported"),
        "{out:?}"
    );
    assert_eq!(rig.waiting.0.load(Ordering::SeqCst), 0);
    let _ = Born("unused".to_owned());
}

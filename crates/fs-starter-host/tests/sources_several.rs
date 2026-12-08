//! Several modules in one window (cut "several modules per window", MW-3), over real fake PROCESSES: `connect_wanted` gives ONE
//! records object, each source read from and written to ITS module although both offer the same form and the same command key; a
//! module that is down is the problem of its sources only; only declared modules are connected. Every test has module names of its
//! own (one process, one runtime folder).
//!
//! Mutants: no declaration check = the undeclared tests are red (a socket appears); writes routed to the first module = the routing
//! test is red (the wrong module's watcher hears them); the raw code passed on = the problem of the broken module carries `cause`.

mod support;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use fs_components_kanban::Answer;
use fs_forms_run::{Coded, FormAt, Records, SourceId, Sources, Want};
use fs_starter_host::sources::{DeclaredModules, ModuleName, StarterSources};
use support::inproc::{InProc, is_up};
use support::requires::{all, module};

const FORM: &str = "cards-in-columns";

fn range(name: &str) -> String {
    format!("{name}@>=0.1.0, <0.2.0")
}

fn want(n: u32, name: &str) -> Want {
    Want {
        n,
        range: range(name),
        data_type: "Card".into(),
        scope: String::new(),
        forms: Vec::new(),
        follows: None,
        template: None,
    }
}

fn installed(names: &[&str]) -> InProc {
    let list: Vec<_> = names.iter().map(|n| module(n, "0.1.0", "[]")).collect();
    all(&list, 5000)
}

fn declaring(s: &InProc, names: &[&str]) -> StarterSources {
    let declared: DeclaredModules = names.iter().map(|n| ModuleName::of_range(n)).collect();
    s.sources.clone().declaring(declared)
}

fn open(sources: &StarterSources, wants: &[Want]) -> Result<Arc<dyn Records>, Coded> {
    sources.connect_wanted(wants, None, Path::new("x"))
}

fn rows_of(records: &Arc<dyn Records>, source: u32) -> usize {
    records
        .forms()
        .iter()
        .filter(|f| f.source == source)
        .map(|f| f.rows.len())
        .sum()
}

fn mv(records: &Arc<dyn Records>, source: u32, card: &str) -> Answer {
    let at = FormAt::new(SourceId::from_layout(source), FORM);
    records.invoke_command(
        at,
        "card.move",
        Some(card),
        &[("column".to_owned(), "done".to_owned())],
    )
}

fn waits_for(what: &str, ok: impl Fn() -> bool) {
    let began = Instant::now();
    while !ok() {
        assert!(began.elapsed() < Duration::from_secs(5), "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn two_modules_with_the_same_form_and_command_are_read_written_and_undone_each_in_its_own() {
    let s = installed(&["al1", "be1"]);
    let window = open(
        &declaring(&s, &["al1", "be1"]),
        &[want(1, "al1"), want(2, "be1")],
    )
    .expect("both");
    assert!(rows_of(&window, 1) > 0 && rows_of(&window, 2) > 0);
    assert!(window.source_problems().is_empty());
    // a watcher on each module: only the module that was written to tells it
    let watch = |m: &str| {
        s.sources
            .connect_held(&range(m), |_| {})
            .expect("a watcher")
    };
    let (a, b) = (watch("al1"), watch("be1"));
    let (a0, b0) = (a.changed(), b.changed());

    assert_eq!(mv(&window, 2, "c1"), Answer::Accepted);
    waits_for("be1 was written", || b.changed() > b0);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(a.changed(), a0, "al1 was not touched");
    assert_eq!(mv(&window, 1, "c1"), Answer::Accepted);
    waits_for("al1 was written", || a.changed() > a0);

    assert_eq!(window.history().undoable, 2);
    let (a1, b1) = (a.changed(), b.changed());
    assert_eq!(window.step_back(false), Answer::Accepted, "last first: al1");
    waits_for("al1 was taken back", || a.changed() > a1);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(b.changed(), b1, "be1 still holds its write");
    assert_eq!(window.step_back(false), Answer::Accepted, "then be1");
    waits_for("be1 was taken back", || b.changed() > b1);
}

#[test]
fn a_module_that_is_down_is_the_problem_of_its_sources_and_the_other_works() {
    let s = installed(&["al2", "be2"]);
    s.break_service("be2");
    let window = open(
        &declaring(&s, &["al2", "be2"]),
        &[want(1, "al2"), want(2, "be2"), want(3, "be2")],
    )
    .expect("the window opens");
    assert!(rows_of(&window, 1) > 0);
    assert_eq!(rows_of(&window, 2) + rows_of(&window, 3), 0);
    assert_eq!(window.unavailable(), None);
    // the code and the module, nothing else: no raw cause, no status, no reason
    let why = Coded::new("host-notice-data-unreachable").with("contract", "be2");
    assert_eq!(
        window.source_problems(),
        [(2, why.clone()), (3, why)],
        "only the sources of be2"
    );
    assert_eq!(mv(&window, 1, "c1"), Answer::Accepted);
    assert_ne!(mv(&window, 2, "c1"), Answer::Accepted);
}

#[test]
fn when_every_module_is_down_the_window_gets_the_error_of_the_first() {
    let s = installed(&["al3", "be3"]);
    s.break_service("al3");
    s.break_service("be3");
    let no = open(
        &declaring(&s, &["al3", "be3"]),
        &[want(1, "al3"), want(2, "be3")],
    )
    .err()
    .expect("nothing to draw");
    assert_eq!(no.code, "host-notice-data-unreachable");
    assert!(format!("{no:?}").contains("al3"), "{no:?}");
}

#[test]
fn a_module_the_description_does_not_declare_is_never_started() {
    const NO: &str = "host-notice-source-module-not-declared";
    let s = installed(&["al4", "be4"]);
    let sources = declaring(&s, &["al4"]);
    let window = open(&sources, &[want(1, "al4"), want(2, "be4")]).expect("al4 opens");
    assert!(rows_of(&window, 1) > 0);
    assert_eq!(rows_of(&window, 2), 0);
    assert_eq!(
        window.source_problems(),
        [(2, Coded::new(NO).with("contract", "be4"))]
    );
    assert_ne!(mv(&window, 2, "c1"), Answer::Accepted);
    // alone, as the first source, and over the one-range door of the port: refused too
    assert_eq!(open(&sources, &[want(1, "be4")]).err().unwrap().code, NO);
    let one = sources.connect(&range("be4"), None, Path::new("x"));
    assert_eq!(one.err().unwrap().code, NO);
    // a description that is no package reaches the module of its first source only
    let loose = open(&s.sources, &[want(1, "al4"), want(2, "be4")]).expect("al4");
    assert_eq!(loose.source_problems()[0].1.code, NO);
    assert!(!is_up(&s.socket_of("be4")), "be4 was never started");
}

#[test]
fn a_second_module_without_a_way_ends_the_start_before_anything_is_opened() {
    let s = installed(&["al5", "be5"]);
    let plan = fs_interfaces::object::LinkPlan::read("be5=linked").unwrap();
    let sources = declaring(&s, &["al5", "be5"]).linked_by(plan);
    let no = open(&sources, &[want(1, "al5"), want(2, "be5")])
        .err()
        .expect("no way to be5");
    assert!(format!("{no:?}").contains("no-link-way"), "{no:?}");
    assert!(!is_up(&s.socket_of("al5")), "al5 was not started either");
}

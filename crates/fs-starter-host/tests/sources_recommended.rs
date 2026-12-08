//! A recommended module (cut "several sources per view", SS-3), over real fake PROCESSES and a `scaffold.toml` read as the host
//! reads it: not installed, it is the open notice of its sources and the window works; installed, it is a module like any other;
//! it never becomes the error of the window and nothing is started or put anywhere for it.
//!
//! Mutants: no absent check = the notice is `host-notice-source-unknown`; every module treated as recommended = a required one that
//! is not there says "not installed"; the first error taken whatever the need = the window of the down test fails with the
//! recommended one.

mod support;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;

use fs_forms_run::{Coded, Records, Sources, Want};
use fs_starter_host::read_package;
use fs_starter_host::sources::StarterSources;
use support::inproc::{InProc, is_up};
use support::requires::{all, module};

fn want(n: u32, name: &str) -> Want {
    Want {
        n,
        range: format!("{name}@>=0.1.0, <0.2.0"),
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

/// The sources of a window of a package with these `(module, recommended)` rows.
fn package(s: &InProc, name: &str, rows: &[(&str, bool)]) -> StarterSources {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("recommended-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut listed = String::new();
    for (m, soft) in rows {
        writeln!(
            listed,
            "[[module]]\nname = \"{m}\"\nkind = \"standard\"\nversion = \"0.1.0\"\nrecommended = {soft}"
        )
        .unwrap();
    }
    let text = format!("[program]\nname = \"{name}\"\n{listed}");
    std::fs::write(dir.join("scaffold.toml"), text).unwrap();
    let read = read_package(&dir).expect("reads").expect("a package");
    s.sources.clone().declaring(read.modules)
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

fn not_installed(name: &str) -> Coded {
    Coded::new("host-notice-module-not-installed")
        .with("contract", name)
        .with("package", format!("fs-module-{name}"))
        .with("action", "install")
}

#[test]
fn a_recommended_module_that_is_not_installed_is_an_open_notice_and_the_window_works() {
    let s = installed(&["ra1"]);
    let sources = package(&s, "one", &[("ra1", false), ("rz1", true)]);
    let window = open(&sources, &[want(1, "ra1"), want(2, "rz1")]).expect("opens");
    assert!(rows_of(&window, 1) > 0);
    assert_eq!(rows_of(&window, 2), 0);
    assert_eq!(window.unavailable(), None);
    assert_eq!(window.source_problems(), [(2, not_installed("rz1"))]);
    // alone it is still no error of the window
    let alone = open(&sources, &[want(1, "rz1")]).expect("never an Err");
    assert_eq!(alone.source_problems(), [(1, not_installed("rz1"))]);
}

#[test]
fn when_the_required_module_is_down_the_error_is_its_own_not_the_missing_recommended_one() {
    let s = installed(&["ra2"]);
    s.break_service("ra2");
    let sources = package(&s, "two", &[("rz2", true), ("ra2", false)]);
    let no = open(&sources, &[want(1, "rz2"), want(2, "ra2")])
        .err()
        .expect("nothing required is there");
    assert_eq!(no.code, "host-notice-data-unreachable");
    assert!(format!("{no:?}").contains("ra2"), "{no:?}");
}

#[test]
fn a_required_module_that_is_not_there_is_not_called_recommended() {
    let s = installed(&["ra3"]);
    let sources = package(&s, "three", &[("ra3", false), ("rz3", false)]);
    let window = open(&sources, &[want(1, "ra3"), want(2, "rz3")]).expect("ra3");
    assert_eq!(
        window.source_problems(),
        [(
            2,
            Coded::new("host-notice-source-unknown").with("contract", "rz3")
        )]
    );
    let no = open(&sources, &[want(1, "rz3")]).err().expect("an error");
    assert_eq!(no.code, "host-notice-source-unknown");
}

#[test]
fn an_installed_recommended_module_is_read_and_an_undeclared_one_beside_it_stays_closed() {
    let s = installed(&["ra4", "rb4", "rc4"]);
    let sources = package(&s, "four", &[("ra4", false), ("rb4", true)]);
    let window = open(&sources, &[want(1, "ra4"), want(2, "rb4"), want(3, "rc4")]).expect("opens");
    assert!(rows_of(&window, 1) > 0 && rows_of(&window, 2) > 0);
    assert_eq!(
        window.source_problems(),
        [(
            3,
            Coded::new("host-notice-source-module-not-declared").with("contract", "rc4")
        )]
    );
    assert!(!is_up(&s.socket_of("rc4")), "rc4 was never started");
}

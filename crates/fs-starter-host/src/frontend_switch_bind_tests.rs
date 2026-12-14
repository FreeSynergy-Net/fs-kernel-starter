//! When the frontend switch is bound: only for a real window of the person. A `--picture`, `--steps` or `--sample-data` run gets none
//! (so a steps file that clicks an "other frontend" line spawns nothing and writes nothing); a normal run gets one.
//!
//! Pattern: none - tests.

use std::fs;
use std::os::unix::fs::MetadataExt;

use fs_forms_run::{Command, Sources};
use fs_starter::SystemPlaces;

use super::*;

const SCAFFOLD: &str = "[program]\nname = \"tasks\"\n\n[[frontend]]\nstandard = \"board\"\nlayout = \"forms/board.toml\"\n\n[[frontend]]\nstandard = \"list\"\nlayout = \"forms/list.toml\"\n";

/// Whether the switch of a run with `extra` words is bound (the lines "other frontend" would be commands).
fn bound(extra: &[&str]) -> bool {
    let top = tempfile::tempdir().expect("folder");
    let root = top.path().join("programs/tasks");
    fs::create_dir_all(root.join("forms")).expect("folder");
    fs::write(root.join("scaffold.toml"), SCAFFOLD).expect("written");
    let from = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/data/fs-tasks/forms/"
    );
    for file in ["board.toml", "list.toml"] {
        fs::copy(format!("{from}{file}"), root.join("forms").join(file)).expect("copied");
    }
    let owner = fs::metadata(top.path()).expect("meta").uid();
    let places = SystemPlaces::for_test(vec![top.path().to_path_buf()], owner);
    let layouts = Layouts::of(&root, &places).expect("layouts");
    let mut words = vec![
        "--description".to_owned(),
        root.to_string_lossy().into_owned(),
        "--frontend".to_owned(),
        "board".to_owned(),
    ];
    words.extend(extra.iter().map(|w| (*w).to_owned()));
    let Ok(Command::Window(c)) = fs_forms_run::parse(&words) else {
        panic!("a window command");
    };
    let sources = bind(
        StarterSources::standard(),
        &Registered::default(),
        Some(&layouts),
        (&c, &words),
        Some("tasks"),
    );
    sources.open_with().available()
}

#[test]
fn a_normal_window_of_the_person_gets_the_switch() {
    assert!(bound(&[]));
}

#[test]
fn a_picture_run_gets_none() {
    assert!(!bound(&["--picture", "/nonexistent/x.png"]));
}

#[test]
fn a_steps_run_gets_none() {
    assert!(!bound(&[
        "--picture",
        "/nonexistent/x.png",
        "--steps",
        "/nonexistent/s.toml"
    ]));
}

#[test]
fn a_sample_data_run_gets_none() {
    assert!(!bound(&["--sample-data"]));
}

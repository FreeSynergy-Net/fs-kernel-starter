//! Package TS-4: a block with a root asks `tree`, a block with a scope asks `page` and groups the records.
#![cfg(target_os = "linux")]

#[path = "support/engine.rs"]
#[allow(dead_code)]
mod engine;
#[path = "support/modules.rs"]
#[allow(dead_code)]
mod modules;

use std::time::Duration;

use engine::FakeEngine;
use fs_kernel_components_scene::{SceneDescription, SceneHost, State};
use fs_kernel_scene_frame::{FrameSize, PixelFormat};
use fs_kernel_scene_stage::vocabulary::kind;
use modules::FakeModules;

const STEP: Duration = Duration::from_millis(100);
const SIZE: FrameSize = FrameSize {
    width: 8,
    height: 4,
};

fn engine() -> FakeEngine {
    FakeEngine::new(PixelFormat::Rgba8UnormSrgb, Box::new(|_, _| [0; 4]))
}

fn persons() -> SceneDescription {
    SceneDescription::read(include_str!("data/persons.toml")).expect("reads")
}

#[test]
fn a_root_asks_the_tree_and_no_page() {
    let modules = FakeModules::default();
    let description = SceneDescription::read(include_str!("data/cube.toml")).expect("reads");
    let mut host = SceneHost::open(description, &modules, Box::new(engine()), SIZE, 1000);
    host.step(STEP, Vec::new());
    assert_eq!(modules.asked.borrow()[0].root, "board-1");
    assert_eq!(modules.asked.borrow()[0].depth, 1);
    assert!(modules.paged.borrow().is_empty());
}

#[test]
fn a_scope_asks_every_page_and_groups_the_records() {
    let modules = FakeModules {
        persons: vec!["ada", "bo"],
        ..FakeModules::default()
    };
    let engine = engine();
    let script = engine.script.clone();
    let mut host = SceneHost::open(persons(), &modules, Box::new(engine), SIZE, 1000);
    host.step(STEP, Vec::new());
    assert_eq!(host.problem(), None);
    assert_eq!(host.board().state(), State::Running);
    assert!(modules.asked.borrow().is_empty(), "no tree is asked");
    let paged = modules.paged.borrow().clone();
    assert_eq!(paged.len(), 2);
    assert_eq!(paged[0].0, "Person");
    assert_eq!(paged[0].1.form, "scene@1.0.0");
    assert_eq!(paged[0].1.scope, "group-1");
    assert_eq!(paged[1].1.cursor, "1");

    let shown = script.borrow().shown.clone().expect("shown");
    assert_eq!((shown.id.as_str(), shown.kind.as_str()), ("", kind::GROUP));
    let ids: Vec<_> = shown.children.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["person-ada", "person-bo"]);
    assert!(shown.children.iter().all(|c| c.kind == kind::MARKER));

    // A change has no subtree to ask by id here: the set is read again.
    host.changed("person-bo");
    host.step(STEP, Vec::new());
    assert!(modules.asked.borrow().is_empty());
    assert_eq!(modules.paged.borrow().len(), 4);
}

#[test]
fn an_endless_set_is_cut_and_said() {
    let modules = FakeModules {
        persons: vec!["ada"],
        endless: true,
        ..FakeModules::default()
    };
    let mut host = SceneHost::open(persons(), &modules, Box::new(engine()), SIZE, 1000);
    host.step(STEP, Vec::new());
    assert_eq!(modules.paged.borrow().len(), 20);
    assert_eq!(host.board().state(), State::Running);
    assert!(host.problem().expect("said").contains("cut"));
}

#[test]
fn a_page_larger_than_the_cap_is_cut_and_said_until_it_fits() {
    let modules = FakeModules {
        persons: vec!["ada"],
        crowd: 2500.into(),
        ..FakeModules::default()
    };
    let engine = engine();
    let script = engine.script.clone();
    let mut host = SceneHost::open(persons(), &modules, Box::new(engine), SIZE, 1000);
    host.step(STEP, Vec::new());
    assert_eq!(modules.paged.borrow()[0].1.limit, 100);
    let shown = script.borrow().shown.clone().expect("shown");
    assert_eq!(shown.children.len(), 2000);
    assert!(host.problem().expect("said").contains("cut"));

    modules.crowd.set(0);
    host.changed("person-ada");
    host.step(STEP, Vec::new());
    assert_eq!(host.problem(), None, "a full read takes the note back");
}

#[test]
fn a_block_names_a_root_or_a_scope() {
    for table in [
        "kind = \"Person\"",
        "kind = \"Person\"\nroot = \"a\"\nscope = \"b\"",
        "kind = \"Person\"\nscope = \"b\"\ndepth = 1",
    ] {
        let text = format!("[scene]\n{table}\n");
        assert!(SceneDescription::read(&text).is_err(), "{table}");
    }
}

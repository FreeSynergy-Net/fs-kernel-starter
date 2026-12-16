//! The loop of the block (build rules A of the scene cut): open, frame, labels, signals, changes, loss, retry, resize.
#![cfg(target_os = "linux")]

#[path = "support/engine.rs"]
mod engine;
#[path = "support/modules.rs"]
mod modules;

use std::time::Duration;

use engine::FakeEngine;
use fs_kernel_components_scene::{SceneDescription, SceneHost, State};
use fs_kernel_scene_frame::{FrameSize, PixelFormat};
use fs_kernel_scene_stage::{Anchor, SceneChange, Signal};
use modules::FakeModules;

const STEP: Duration = Duration::from_millis(100);
const SIZE: FrameSize = FrameSize {
    width: 8,
    height: 4,
};

fn description() -> SceneDescription {
    SceneDescription::read(include_str!("data/cube.toml")).expect("reads")
}

#[test]
fn open_frame_signal_change_loss_retry_resize() {
    let modules = FakeModules::default();
    let engine = FakeEngine::new(PixelFormat::Rgba8UnormSrgb, Box::new(|_, _| [1, 2, 3, 4]));
    let script = engine.script.clone();
    let mut host = SceneHost::open(description(), &modules, Box::new(engine), SIZE, 1000);
    let board = host.board();
    assert_eq!(board.state(), State::Loading);

    script.borrow_mut().anchors = vec![Anchor {
        node: "e2".into(),
        x: 1.0,
        y: 2.0,
        distance: 1.0,
        in_sight: true,
    }];
    host.step(STEP, Vec::new());
    assert_eq!(host.problem(), None);
    assert_eq!(board.state(), State::Running);
    assert_eq!(modules.asked.borrow()[0].form, "scene@1.0.0");
    assert_eq!(script.borrow().shown.as_ref().expect("shown").id, "board-1");
    assert_eq!(&board.picture().expect("picture").rgba[..4], [1, 2, 3, 255]);
    assert_eq!(board.labels()[0].text, "Pawn");

    script.borrow_mut().signals = vec![Signal {
        key: "scene.picked".into(),
        node: "e2".into(),
        of: "Piece".into(),
        ..Signal::default()
    }];
    host.step(STEP, Vec::new());
    assert!(script.borrow().log.contains(&"release 0".to_owned()));
    assert_eq!(modules.sent.borrow()[0].what.record.as_deref(), Some("e2"));
    assert!(
        script.borrow().changes.is_empty(),
        "never patched from the signal"
    );
    host.step(STEP, Vec::new());
    assert!(matches!(
        &script.borrow().changes[..],
        [SceneChange::Put { parent, node }] if parent == "board-1" && node.id == "e2"
    ));

    host.resize(FrameSize {
        width: 16,
        height: 8,
    });
    host.step(STEP, Vec::new());
    assert!(!script.borrow().log.contains(&"open 16x8".to_owned()));
    host.step(STEP, Vec::new());
    assert!(script.borrow().log.contains(&"open 16x8".to_owned()));
    assert_eq!(board.picture().expect("picture").width, 16);

    script.borrow_mut().lost = true;
    host.step(STEP, Vec::new());
    assert_eq!(board.state(), State::Unavailable);
    assert!(board.picture().is_none());
    assert!(host.problem().expect("why").contains("scripted"));
    script.borrow_mut().lost = false;
    board.ask_retry();
    host.step(STEP, Vec::new());
    assert_eq!(board.state(), State::Running);
}

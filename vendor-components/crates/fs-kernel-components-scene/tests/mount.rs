//! The block steps itself from its paints, and Blinc events reach the engine as the contract's raw input.
#![cfg(target_os = "linux")]

#[path = "support/engine.rs"]
#[allow(dead_code)]
mod engine;
#[path = "support/modules.rs"]
#[allow(dead_code)]
mod modules;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use blinc_core::events::{EventType, event_types};
use blinc_layout::event_handler::EventContext;
use blinc_layout::tree::LayoutNodeId;
use engine::{FakeEngine, Script};
use fs_kernel_components_scene::{SceneDescription, SceneHost, SceneMount, State};
use fs_kernel_scene_frame::{FrameSize, PixelFormat, SceneInput};
use modules::FakeModules;

fn mounted() -> (SceneMount, Rc<RefCell<Script>>) {
    let engine = FakeEngine::new(PixelFormat::Rgba8UnormSrgb, Box::new(|_, _| [0; 4]));
    let script = engine.script.clone();
    let description = SceneDescription::read(include_str!("data/cube.toml")).expect("reads");
    let modules: &'static FakeModules = Box::leak(Box::default());
    let size = FrameSize {
        width: 200,
        height: 100,
    };
    let host = SceneHost::open(description, modules, Box::new(engine), size, 1000);
    (SceneMount::new(host), script)
}

fn paint(mount: &SceneMount, width: f32, height: f32) {
    std::thread::sleep(Duration::from_millis(2));
    mount.paint(width, height);
}

fn event(kind: EventType) -> EventContext {
    let mut event = EventContext::new(kind, LayoutNodeId::default());
    (event.bounds_width, event.bounds_height) = (100.0, 50.0);
    (event.local_x, event.local_y) = (25.0, 10.0);
    event
}

#[test]
fn a_paint_without_room_opens_the_block_and_keeps_its_size() {
    let (mount, script) = mounted();
    assert_eq!(mount.board().state(), State::Loading);
    paint(&mount, 0.0, 0.0);
    assert_eq!(mount.board().state(), State::Running);
    assert_eq!(script.borrow().log[0], "open 200x100");
}

#[test]
fn a_room_of_another_size_is_taken_over_after_it_settled() {
    let (mount, script) = mounted();
    for _ in 0..100 {
        paint(&mount, 300.0, 150.0);
    }
    assert!(script.borrow().log.iter().any(|l| l == "open 300x150"));
}

#[test]
fn events_arrive_in_pixels_of_the_picture() {
    let (mount, script) = mounted();
    paint(&mount, 0.0, 0.0);
    mount.event(&event(event_types::POINTER_DOWN));
    let mut wheel = event(event_types::SCROLL);
    wheel.scroll_delta_y = 40.0;
    mount.event(&wheel);
    let mut key = event(event_types::KEY_DOWN);
    key.key_code = 87;
    mount.event(&key);
    mount.event(&event(event_types::BLUR));
    mount.event(&key);
    mount.event(&event(event_types::POINTER_LEAVE));
    paint(&mount, 0.0, 0.0);
    assert_eq!(
        script.borrow().inputs,
        [
            SceneInput::Focus(true),
            SceneInput::PointerMoved { x: 50.0, y: 20.0 },
            SceneInput::PointerButton {
                button: 0,
                down: true
            },
            SceneInput::Wheel {
                dx: -0.0,
                dy: -40.0
            },
            SceneInput::Key {
                code: "KeyW".into(),
                down: true
            },
            SceneInput::Focus(false),
            SceneInput::PointerLeft,
        ]
    );
}

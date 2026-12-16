//! Pattern: Strategy – the pointer events (names and meaning after W3C Pointer Events and UI Events).

use blinc_core::events::{EventType, event_types};
use blinc_layout::event_handler::EventContext;
use fs_interfaces::object::Keyed;
use fs_kernel_scene_frame::SceneInput;

use super::{Seen, Translate};

pub(super) fn all() -> Vec<Box<dyn Translate>> {
    vec![
        Box::new(Moved),
        Box::new(Down),
        Box::new(Up),
        Box::new(Left),
        Box::new(Wheel),
    ]
}

/// The position of the event in pixels of the picture; nothing while there is no picture or no room.
#[allow(clippy::cast_precision_loss)] // picture sides are at most a few thousand pixels
fn moved(event: &EventContext, seen: &mut Seen) {
    let (width, height) = seen.picture;
    if width == 0 || event.bounds_width <= 0.0 || event.bounds_height <= 0.0 {
        return;
    }
    seen.push(SceneInput::PointerMoved {
        x: event.local_x / event.bounds_width * width as f32,
        y: event.local_y / event.bounds_height * height as f32,
    });
}

/// Pattern: Strategy – the pointer moved over the picture (also while a button is held).
struct Moved;

impl Keyed for Moved {
    fn key(&self) -> &'static str {
        "pointermove"
    }
}

impl Translate for Moved {
    fn event(&self) -> EventType {
        event_types::POINTER_MOVE
    }

    fn translate(&self, event: &EventContext, seen: &mut Seen) {
        moved(event, seen);
    }
}

/// Pattern: Strategy – a button went down: the block takes the focus, the place is told first.
struct Down;

impl Keyed for Down {
    fn key(&self) -> &'static str {
        "pointerdown"
    }
}

impl Translate for Down {
    fn event(&self) -> EventType {
        event_types::POINTER_DOWN
    }

    fn translate(&self, event: &EventContext, seen: &mut Seen) {
        seen.focus(true);
        moved(event, seen);
        seen.push(SceneInput::PointerButton {
            button: event.mouse_button,
            down: true,
        });
    }
}

/// Pattern: Strategy – a button went up.
struct Up;

impl Keyed for Up {
    fn key(&self) -> &'static str {
        "pointerup"
    }
}

impl Translate for Up {
    fn event(&self) -> EventType {
        event_types::POINTER_UP
    }

    fn translate(&self, event: &EventContext, seen: &mut Seen) {
        seen.push(SceneInput::PointerButton {
            button: event.mouse_button,
            down: false,
        });
    }
}

/// Pattern: Strategy – the pointer left the picture.
struct Left;

impl Keyed for Left {
    fn key(&self) -> &'static str {
        "pointerleave"
    }
}

impl Translate for Left {
    fn event(&self) -> EventType {
        event_types::POINTER_LEAVE
    }

    fn translate(&self, _: &EventContext, seen: &mut Seen) {
        seen.push(SceneInput::PointerLeft);
    }
}

/// Pattern: Strategy – wheel or two-finger scroll, in pixels with the signs of W3C `WheelEvent` (Blinc's are the opposite:
/// positive is towards the top).
struct Wheel;

impl Keyed for Wheel {
    fn key(&self) -> &'static str {
        "wheel"
    }
}

impl Translate for Wheel {
    fn event(&self) -> EventType {
        event_types::SCROLL
    }

    fn translate(&self, event: &EventContext, seen: &mut Seen) {
        seen.push(SceneInput::Wheel {
            dx: -event.scroll_delta_x,
            dy: -event.scroll_delta_y,
        });
    }
}

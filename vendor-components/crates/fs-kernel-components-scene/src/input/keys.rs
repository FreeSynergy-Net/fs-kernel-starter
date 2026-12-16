//! Pattern: Strategy – the keys, named as W3C `KeyboardEvent.code`.
//!
//! Blinc broadcasts keys to every listener, so they count only while the block has the focus. Blinc's numbers name the
//! LOGICAL key (the layout's), not the physical one: on another layout than QWERTY the code differs from W3C's.

use blinc_core::events::{EventType, event_types};
use blinc_layout::event_handler::EventContext;
use fs_interfaces::object::Keyed;
use fs_kernel_scene_frame::SceneInput;

use super::{Seen, Translate};

/// Blinc's numbers of the keys that are neither a letter nor a digit.
const NAMED: [(u32, &str); 38] = [
    (8, "Backspace"),
    (9, "Tab"),
    (13, "Enter"),
    (27, "Escape"),
    (32, "Space"),
    (33, "PageUp"),
    (34, "PageDown"),
    (35, "End"),
    (36, "Home"),
    (37, "ArrowLeft"),
    (38, "ArrowUp"),
    (39, "ArrowRight"),
    (40, "ArrowDown"),
    (45, "Insert"),
    (93, "ContextMenu"),
    (112, "F1"),
    (113, "F2"),
    (114, "F3"),
    (115, "F4"),
    (116, "F5"),
    (117, "F6"),
    (118, "F7"),
    (119, "F8"),
    (120, "F9"),
    (121, "F10"),
    (122, "F11"),
    (123, "F12"),
    (127, "Delete"),
    (186, "Semicolon"),
    (187, "Equal"),
    (188, "Comma"),
    (189, "Minus"),
    (190, "Period"),
    (191, "Slash"),
    (192, "Backquote"),
    (219, "BracketLeft"),
    (220, "Backslash"),
    (221, "BracketRight"),
];

fn code(number: u32) -> Option<String> {
    let letter_or_digit = char::from_u32(number);
    if let Some(letter) = letter_or_digit.filter(char::is_ascii_uppercase) {
        return Some(format!("Key{letter}"));
    }
    if let Some(digit) = letter_or_digit.filter(char::is_ascii_digit) {
        return Some(format!("Digit{digit}"));
    }
    if number == 222 {
        return Some("Quote".to_owned());
    }
    NAMED
        .iter()
        .find(|(n, _)| *n == number)
        .map(|(_, name)| (*name).to_owned())
}

/// Pattern: Strategy – a key went down or up; one object each.
struct Key {
    name: &'static str,
    event: EventType,
    down: bool,
}

pub(super) fn all() -> Vec<Box<dyn Translate>> {
    vec![
        Box::new(Key {
            name: "keydown",
            event: event_types::KEY_DOWN,
            down: true,
        }),
        Box::new(Key {
            name: "keyup",
            event: event_types::KEY_UP,
            down: false,
        }),
    ]
}

impl Keyed for Key {
    fn key(&self) -> &str {
        self.name
    }
}

impl Translate for Key {
    fn event(&self) -> EventType {
        self.event
    }

    fn translate(&self, event: &EventContext, seen: &mut Seen) {
        if !seen.focused {
            return;
        }
        if let Some(code) = code(event.key_code) {
            seen.push(SceneInput::Key {
                code,
                down: self.down,
            });
        }
    }
}

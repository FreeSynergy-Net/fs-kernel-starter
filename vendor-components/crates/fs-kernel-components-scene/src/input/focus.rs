//! Pattern: Strategy – gaining and losing the keyboard focus.

use blinc_core::events::{EventType, event_types};
use blinc_layout::event_handler::EventContext;
use fs_interfaces::object::Keyed;

use super::{Seen, Translate};

/// Pattern: Strategy – one object for gaining, one for losing.
struct Focus {
    name: &'static str,
    event: EventType,
    has: bool,
}

pub(super) fn all() -> Vec<Box<dyn Translate>> {
    vec![
        Box::new(Focus {
            name: "focus",
            event: event_types::FOCUS,
            has: true,
        }),
        Box::new(Focus {
            name: "blur",
            event: event_types::BLUR,
            has: false,
        }),
    ]
}

impl Keyed for Focus {
    fn key(&self) -> &str {
        self.name
    }
}

impl Translate for Focus {
    fn event(&self) -> EventType {
        self.event
    }

    fn translate(&self, _: &EventContext, seen: &mut Seen) {
        seen.focus(self.has);
    }
}

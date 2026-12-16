//! Pattern: Strategy (in a Registry) – Blinc events become the raw input of the contract; each kind of event is one object,
//! a new one is a new object and one line here.
//!
//! Positions are given in pixels of the picture that is shown (origin top left). Nothing here knows what the input means:
//! that is the engine's (camera, picking) and, through signals, the modules'.

mod focus;
mod keys;
mod pointer;

use std::cell::RefCell;
use std::rc::Rc;

use blinc_core::events::EventType;
use blinc_layout::event_handler::EventContext;
use fs_interfaces::object::{Keyed, Registry};
use fs_kernel_scene_frame::SceneInput;

/// What the translators need to know besides the event.
#[derive(Default)]
pub(crate) struct Seen {
    /// Pixels of the shown picture; `(0, 0)` while there is none.
    pub(crate) picture: (u32, u32),
    /// The block has the keyboard focus.
    pub(crate) focused: bool,
    queue: Vec<SceneInput>,
}

impl Seen {
    pub(crate) fn push(&mut self, input: SceneInput) {
        self.queue.push(input);
    }

    pub(crate) fn focus(&mut self, focused: bool) {
        if self.focused != focused {
            self.focused = focused;
            self.push(SceneInput::Focus(focused));
        }
    }
}

/// Pattern: Strategy – what one kind of Blinc event means as raw input.
pub(crate) trait Translate: Keyed {
    /// The Blinc event this object reads.
    fn event(&self) -> EventType;

    fn translate(&self, event: &EventContext, seen: &mut Seen);
}

fn translators() -> Registry<dyn Translate> {
    let mut all: Registry<dyn Translate> = Registry::new();
    for one in pointer::all()
        .into_iter()
        .chain(keys::all())
        .chain(focus::all())
    {
        all.register(one).expect("event keys are distinct");
    }
    all
}

/// The input of one block, collected between two host frames. Every clone is the same collection.
#[derive(Clone)]
pub(crate) struct Input {
    translators: Rc<Registry<dyn Translate>>,
    seen: Rc<RefCell<Seen>>,
}

impl Default for Input {
    fn default() -> Self {
        Self {
            translators: Rc::new(translators()),
            seen: Rc::default(),
        }
    }
}

impl Input {
    /// The Blinc events the block listens to.
    pub(crate) fn events(&self) -> Vec<EventType> {
        self.translators.iter().map(Translate::event).collect()
    }

    pub(crate) fn take(&self, event: &EventContext) {
        let mut seen = self.seen.borrow_mut();
        for one in self.translators.iter() {
            if one.event() == event.event_type {
                one.translate(event, &mut seen);
            }
        }
    }

    pub(crate) fn picture_is(&self, size: (u32, u32)) {
        self.seen.borrow_mut().picture = size;
    }

    pub(crate) fn drain(&self) -> Vec<SceneInput> {
        std::mem::take(&mut self.seen.borrow_mut().queue)
    }
}

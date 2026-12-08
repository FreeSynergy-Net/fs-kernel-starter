//! The ONE table of a window: part -> the handle the host holds for it. The parts a window needs stand in the order they were
//! opened (each after the parts it needs, its own module last); dropping the table lets them go in the reverse order.
//!
//! Pattern: Registry (part -> handle, in open order) + RAII (the handle is the registration; the drop is the end).

use std::sync::Arc;

use fs_rpc::Hold;

use super::end::EndOnDrop;
use super::session::Session;

/// How a part is held: level 1 only keeps the connection; level 2 is a [`Session`] (history, watch).
pub(super) enum Held {
    /// RAII: the handle is the registration, only dropping it matters.
    Plain(#[allow(dead_code)] Hold),
    Session(Arc<Session>),
}

/// One line of the table. Field order is drop order: the hold goes first, then the guard that ends the service.
struct Link {
    part: String,
    held: Held,
    _end: Option<EndOnDrop>,
}

/// The table. A part stands in it once.
#[derive(Default)]
pub(super) struct Links(Vec<Link>);

impl Links {
    /// Put the handle of `part` in; `end` ends the service when the handle is gone (a one-time run that started it).
    pub(super) fn put(&mut self, part: &str, held: Held, end: Option<EndOnDrop>) {
        self.0.push(Link {
            part: part.to_owned(),
            held,
            _end: end,
        });
    }

    /// The handle of `part`.
    pub(super) fn get(&self, part: &str) -> Option<&Held> {
        self.0.iter().find(|l| l.part == part).map(|l| &l.held)
    }

    /// The parts in the order they were opened.
    pub(super) fn parts(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|l| l.part.as_str())
    }
}

impl Drop for Links {
    fn drop(&mut self) {
        // the last opened is the first to go (a Vec would drop its first element first)
        while let Some(link) = self.0.pop() {
            drop(link);
        }
    }
}

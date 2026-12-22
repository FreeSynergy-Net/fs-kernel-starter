//! Whether a module that answered a read is waiting for its owner: the page carries the typed notice `not-set-up-yet`
//! (`fs_kernel_interfaces::module::Notice`, kind `kinds::NOT_SET_UP_YET`). This file is the ONE place that reads the notice; no other file compares a
//! kind word. Everything the service answers is foreign data: a notice that is not well formed is no notice (tolerant reader).
//!
//! Pattern: Specification (the one question "does this page say the module waits for its owner?") over the Value Object `Notice`.

use fs_kernel_interfaces::formsource_capnp::record_page;
use fs_kernel_interfaces::module::{Notice, kinds};

/// What a read said of the module behind it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Standing {
    /// The page carries no notice that the module waits (it may still be empty).
    #[default]
    Ready,
    /// The page is empty because the module waits for its owner ("me" is not made yet): it will answer later.
    WaitingForOwner,
}

impl Standing {
    /// The standing a page says; a page without a well formed notice, or with a notice of another kind, says `Ready`.
    #[must_use]
    pub(super) fn of(page: record_page::Reader<'_>) -> Self {
        let waiting = page.get_notice().is_ok_and(|wire| {
            let (Ok(kind), Ok(text)) = (wire.get_kind(), wire.get_text()) else {
                return false;
            };
            let (Ok(kind), Ok(text)) = (kind.to_str(), text.to_str()) else {
                return false;
            };
            Notice::from_wire(kind, text).is_some_and(|n| n.says(kinds::NOT_SET_UP_YET))
        });
        if waiting {
            Self::WaitingForOwner
        } else {
            Self::Ready
        }
    }

    /// The more waiting of two: one waiting page makes the whole read waiting.
    #[must_use]
    pub(super) fn with(self, other: Self) -> Self {
        if self == Self::WaitingForOwner {
            self
        } else {
            other
        }
    }

    /// Whether the module still waits.
    #[must_use]
    pub fn is_waiting(self) -> bool {
        self == Self::WaitingForOwner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page_with(
        kind: Option<(&str, &str)>,
    ) -> capnp::message::Builder<capnp::message::HeapAllocator> {
        let mut message = capnp::message::Builder::new_default();
        {
            let mut page = message.init_root::<record_page::Builder<'_>>();
            if let Some((k, t)) = kind {
                let mut n = page.reborrow().init_notice();
                n.set_kind(k);
                n.set_text(t);
            }
        }
        message
    }

    fn standing(kind: Option<(&str, &str)>) -> Standing {
        let message = page_with(kind);
        Standing::of(message.get_root_as_reader().expect("a page"))
    }

    #[test]
    fn only_the_notice_not_set_up_yet_says_the_module_waits() {
        assert_eq!(
            standing(Some(("not-set-up-yet", "common.not-set-up-yet"))),
            Standing::WaitingForOwner
        );
        // no notice, another kind, and a notice that is not well formed all read as ready
        assert_eq!(standing(None), Standing::Ready);
        assert_eq!(
            standing(Some(("unavailable", "common.not-set-up-yet"))),
            Standing::Ready
        );
        assert_eq!(
            standing(Some(("not-set-up-yet", "no text"))),
            Standing::Ready
        );
    }

    #[test]
    fn one_waiting_page_makes_the_read_waiting() {
        let (w, r) = (Standing::WaitingForOwner, Standing::Ready);
        assert_eq!(r.with(w), w);
        assert_eq!(w.with(r), w);
        assert_eq!(r.with(r), r);
    }
}

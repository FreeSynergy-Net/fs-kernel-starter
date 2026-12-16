//! What a ruling makes of an aspect.
//!
//! Pattern: Value Object – there is no variant of a locked look without its reason, so one cannot be built.
//! The table of Addendum 5 §A5.4 stands ONLY in [`Decided::of`].

use fs_kernel_decision::{Pending, Ruling, Why};

use super::{Allowed, Reason};

/// Pattern: Value Object – what a decider answers about. A closed set of four.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Aspect {
    /// Is it there at all.
    Show,
    /// Can it be used.
    Use,
    /// Can its value be changed.
    Write,
    /// Is its value right.
    Value,
}

/// Pattern: Value Object – a state somebody decided. A closed set, the words of the contract.
#[derive(Clone, Debug)]
pub enum Decided {
    /// `hidden`.
    Hidden,
    /// `disabled`.
    Disabled(Reason),
    /// `unsupported`.
    Unsupported(Reason),
    /// `locked` (right × mode).
    Locked(Reason),
    /// `readonly`.
    ReadOnly(Reason),
    /// `invalid`.
    Invalid(Reason),
    /// `busy`, with what it waits for.
    Busy(Pending),
    /// The value exists, not for this reader (A6.3). Made ONLY by `States::shown`; [`Decided::of`] never yields it.
    Withheld(Reason),
}

impl Decided {
    /// The word of the contract, with the place in the drawing order when several hold (A5.5, A6.3).
    pub(crate) fn word(&self) -> (u8, &'static str) {
        match self {
            Self::Hidden => (0, "hidden"),
            Self::Withheld(_) => (1, "withheld"),
            Self::Locked(_) => (2, "locked"),
            Self::Unsupported(_) => (2, "unsupported"),
            Self::Disabled(_) => (2, "disabled"),
            Self::ReadOnly(_) => (3, "readonly"),
            Self::Busy(_) => (4, "busy"),
            Self::Invalid(_) => (5, "invalid"),
        }
    }

    /// The reason, where the state has one.
    pub(crate) fn reason(&self) -> Option<&Reason> {
        match self {
            Self::Hidden | Self::Busy(_) => None,
            Self::Disabled(r)
            | Self::Unsupported(r)
            | Self::Locked(r)
            | Self::ReadOnly(r)
            | Self::Invalid(r)
            | Self::Withheld(r) => Some(r),
        }
    }

    /// Same state, same reason, same wait.
    pub(crate) fn same(&self, other: &Self) -> bool {
        let waits = match (self, other) {
            (Self::Busy(a), Self::Busy(b)) => a == b,
            _ => true,
        };
        waits && self.word() == other.word() && self.reason() == other.reason()
    }

    /// Whether a container passes it down: not what is about its own value.
    pub(crate) fn passes_down(&self) -> bool {
        !matches!(self, Self::Invalid(_) | Self::Withheld(_))
    }

    /// The state `ruling` makes of `aspect`; `None` = nothing to mark.
    #[must_use]
    pub fn of(aspect: Aspect, ruling: Ruling<Allowed, Reason>) -> Option<Self> {
        match ruling {
            Ruling::Yes(Allowed) => None,
            Ruling::No(reason) => Some(match aspect {
                Aspect::Show => Self::Hidden,
                Aspect::Use => match reason.kind().status().code() {
                    403 => Self::Locked(reason),
                    501 => Self::Unsupported(reason),
                    _ => Self::Disabled(reason),
                },
                Aspect::Write => Self::ReadOnly(reason),
                Aspect::Value => Self::Invalid(reason),
            }),
            Ruling::Nothing => match aspect {
                Aspect::Show | Aspect::Use => Some(Self::Hidden),
                Aspect::Write => Some(Self::ReadOnly(Reason::no_say())),
                Aspect::Value => None,
            },
            Ruling::NotYet(pending) => Some(Self::Busy(pending)),
        }
    }
}

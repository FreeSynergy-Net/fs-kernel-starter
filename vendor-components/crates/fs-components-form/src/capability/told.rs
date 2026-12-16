//! The answer to "do this".
//!
//! Pattern: Result Object – the four answers of the decision standard, no second yes/no: `No` carries why, `Nothing` = not
//! mine (a key not handled), `NotYet` = under way.

use std::sync::{Mutex, MutexGuard, PoisonError};

use fs_kernel_decision::Ruling;

use crate::state::Reason;

/// Pattern: Value Object – it was done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Done {
    /// Something changed.
    Changed,
    /// It was so already.
    Unchanged,
}

/// What a state object answers when it is told something.
pub type Told = Ruling<Done, Reason>;

/// Changed or not.
pub(crate) fn done(changed: bool) -> Told {
    Told::Yes(if changed {
        Done::Changed
    } else {
        Done::Unchanged
    })
}

/// Two answers as one (`Ruling::and`): something changed if one of them changed something.
pub(crate) fn both(left: Told, right: Told) -> Told {
    left.and(right, |a, b| if a == Done::Changed { a } else { b })
}

/// The lock of a state object; a poisoned lock still holds the state.
pub(crate) fn lock<T>(held: &Mutex<T>) -> MutexGuard<'_, T> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}

//! Whether the settings service is only waiting for its owner: the cause of a `store-unreachable` is the kind `not-set-up-yet`
//! (`fs_kernel_interfaces::module::kinds::NOT_SET_UP_YET`, the typed word, never a copy of it). While it waits the person is not told
//! of a fault: the value stays the default and the start of the owner makes the service answer.
//!
//! Pattern: Specification (the one question "is this store problem only the wait for the owner?") over the code of fs-settings.

use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::object::Keyed;
use fs_kernel_types::coded::Param;
use fs_settings::{Coded, SettingCode};

/// The wait of the settings service for its owner.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WaitingForOwner;

impl WaitingForOwner {
    /// Is `why` a `store-unreachable` whose cause is `not-set-up-yet`? Any other code, or another cause, is a fault to be said.
    #[must_use]
    pub(crate) fn is(why: &Coded<SettingCode>) -> bool {
        why.code() == SettingCode::StoreUnreachable
            && why.params().any(|(key, value)| {
                key == "cause"
                    && matches!(value, Param::Text(t) if t == kinds::NOT_SET_UP_YET.key())
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unreachable(cause: &str) -> Coded<SettingCode> {
        Coded::new(SettingCode::StoreUnreachable).with_text("cause", cause)
    }

    #[test]
    fn only_the_wait_for_the_owner_is_the_wait() {
        assert!(WaitingForOwner::is(&unreachable("not-set-up-yet")));
        assert!(!WaitingForOwner::is(&unreachable("no-server")));
        assert!(!WaitingForOwner::is(&Coded::new(
            SettingCode::StoreUnreachable
        )));
        let other = Coded::new(SettingCode::StoreBroken).with_text("cause", "not-set-up-yet");
        assert!(!WaitingForOwner::is(&other));
    }
}

//! The way from the face into the draft.
//!
//! Pattern: Protection Proxy – typing passes only while the value may be written.

use std::sync::Arc;

use fs_components_form::capability::{Draft, DraftAt, Told};
use fs_components_form::state::States;
use fs_types::value_kind::Written;

/// Pattern: Protection Proxy – what the face types reaches the draft only while the value may be written.
#[derive(Clone)]
pub(super) struct Typing {
    pub(super) draft: Arc<Draft>,
    pub(super) states: Arc<States>,
}

impl Typing {
    pub(super) fn takes(&self, text: &str) {
        if matches!(self.states.writable(), Told::Yes(_)) {
            let _told = self.draft.type_in(&DraftAt::default(), &Written::new(text));
        }
    }
}

//! The native message box (Windows `MessageBoxW`, macOS `NSAlert`) through `rfd`.
//!
//! Pattern: Adapter over `rfd` as a [`Teller`]. It waits for the person to press OK.

use super::{Notice, Teller};

/// The message box of the system.
pub(super) struct MessageBox;

impl Teller for MessageBox {
    fn tell(&self, notice: &Notice) {
        let _ = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Warning)
            .set_title(&notice.title)
            .set_description(&notice.alone)
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
    }
}

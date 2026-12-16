//! The sentence for a graphics failure, in the person's language (`texts/*.mf2`).
//!
//! Pattern: Facade over the host's text catalog (the word id is a const, the sentence lives in the texts).

use crate::sources::outdated_words::said;

/// The word id of the sentence (en and de in `texts/`).
pub(super) const GRAPHICS_FAILED: &str = "host-gpu-failed";

/// "This graphics card cannot run the program ...".
pub(super) fn graphics_failed() -> String {
    said(GRAPHICS_FAILED, "", &fs_forms_run::session_locale())
}

/// The word id of the sentence said when the window was not opened (en and de in `texts/`).
pub(super) const WINDOW_NOT_OPENED: &str = "host-gpu-not-opened";

/// "The window was not opened ...", with the way to try anyway.
pub(super) fn window_not_opened() -> String {
    said(WINDOW_NOT_OPENED, "", &fs_forms_run::session_locale())
}

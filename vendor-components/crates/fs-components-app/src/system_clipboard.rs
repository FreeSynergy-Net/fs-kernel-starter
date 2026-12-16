//! The clipboard of the system behind the port [`Clipboard`]: text only, through the two calls the toolkit already has for its text
//! fields (`arboard` underneath; no second clipboard library). Give it ONLY to a window a person works in; a picture, a played input,
//! a run or a bot gets `NoClipboard`.
//!
//! No test calls `put` or `take`: a test must not touch a real clipboard. The rule "only text leaves" is [`Clip::text`], tested there.
//!
//! Pattern: Adapter.

use blinc_layout::widgets::text_edit::{clipboard_read, clipboard_write};
use fs_components_commands::{Clip, ClipRefused, Clipboard};

/// The system clipboard, text only.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClipboard;

impl Clipboard for SystemClipboard {
    fn put(&self, clip: &Clip) -> Result<(), ClipRefused> {
        if clipboard_write(clip.text()?) {
            Ok(())
        } else {
            Err(ClipRefused::NoClipboard)
        }
    }

    fn take(&self) -> Result<Clip, ClipRefused> {
        clipboard_read().map(Clip::plain).ok_or(ClipRefused::Empty)
    }
}

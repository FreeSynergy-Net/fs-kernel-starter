//! What the reader did, as one object.
//!
//! Pattern: Parameter Object – trigger word, menu entry and whether the dialog was answered.

use super::trigger;

/// What the reader did: the trigger word and, at the slot `menu`, the entry of the context menu. A parameter object, so the entry
/// cannot be mixed up with the record (a second optional text next to it).
///
/// Pattern: Parameter Object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gesture<'a> {
    /// The trigger word (see [`trigger`]).
    pub trigger: &'a str,
    /// The name of the entry of the context menu; only for the trigger `menu`, `None` for every other trigger.
    pub entry: Option<&'a str>,
    /// The reader already answered the dialog of this command (confirmed, or filled the fields; the values come as args). After an edit
    /// only the CHANGED fields come, a field the reader emptied as [`WriteValue::Clear`](super::WriteValue::Clear); a new record gets every field that was filled.
    pub answered: bool,
}

impl<'a> Gesture<'a> {
    /// A gesture without an entry.
    #[must_use]
    pub const fn new(trigger: &'a str) -> Self {
        Self {
            trigger,
            entry: None,
            answered: false,
        }
    }

    /// The trigger `menu` at the entry `entry` of the context menu.
    #[must_use]
    pub const fn menu_entry(entry: &'a str) -> Self {
        Self {
            trigger: trigger::MENU,
            entry: Some(entry),
            answered: false,
        }
    }

    /// The same gesture after the reader answered the dialog of its command.
    #[must_use]
    pub const fn answered(mut self) -> Self {
        self.answered = true;
        self
    }
}

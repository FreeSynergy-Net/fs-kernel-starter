//! The write port of a form (SW-2): what a component asks of the host when the reader changes something,
//! in the words of the form channels (named by channel, not by the fields of a module) (`move`, `create`, `remove`), never in the words of a program.
//!
//! The component knows two things only: whether a channel may be used now for a record (`can`: the host's answer, never a guess
//! of ours; `false` means the control is drawn locked and nothing is sent), and the call itself (`send`) with its answer. The
//! answer carries what the host made or changed (`WriteDone`, the field `result` of `FormSource.invoke`: the record and a short
//! code-like text), or a refusal as a code with parameters (`WriteRefused`), never a sentence of a foreign program.
//!
//! Besides the channels there are the GESTURES (`may_fire`, `fire`, words in [`trigger`]): the component names what the reader did (`drop`),
//! the host finds the `[[action]]` that binds it (at the slot `menu` by the name of the entry, see [`Gesture`]). A gesture no action binds is refused with `gesture-unbound`, a menu without a chosen entry where several actions hang with `gesture-ambiguous`.
//!
//! Pattern: Port (trait) with a Null object (`NoWrite`: nothing may be written).

use crate::ask::CommandAsk;
use crate::menu::MenuLine;

mod answer;
mod arg_value;
mod gesture;
mod words;

pub use answer::{
    ASK_UNSUPPORTED, GESTURE_AMBIGUOUS, GESTURE_UNBOUND, UNSUPPORTED, WriteDone, WriteRefused,
};
pub use arg_value::{WriteArg, WriteValue};
pub use gesture::Gesture;
pub use words::{arg, channel, trigger};

/// Pattern: Port (the write side of a form behind the host) with a Null object ([`NoWrite`]); the gesture methods default to the
/// refusal `gesture-unbound`, so no adapter breaks and nothing is sent by a detour through `send`.
pub trait FormWrite: Send + Sync {
    /// May `channel` be used now, for `record` (`None`: the channel is not about one record, like `create`)? The host decides
    /// (rights, state); `false` means: draw the control locked and send nothing.
    fn can(&self, channel: &str, record: Option<&str>) -> bool;

    /// Call `channel` for `record` with `args`.
    ///
    /// # Errors
    /// A [`WriteRefused`] when the host does not do it.
    fn send(
        &self,
        channel: &str,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused>;

    /// May the gesture be used now, for `record`? `Err` = draw the control locked and show the reason (unbound, no right, ...). The
    /// host gives every PLACE its own `FormWrite`, so the place is not a parameter. The entry of the gesture is explained at
    /// [`FormWrite::fire`].
    ///
    /// # Errors
    /// The reason as a code. Default: [`WriteRefused::unbound`].
    fn may_fire(&self, gesture: Gesture<'_>, _record: Option<&str>) -> Result<(), WriteRefused> {
        Err(WriteRefused::unbound(gesture.trigger))
    }

    /// [`FormWrite::may_fire`] with the arguments the gesture would carry (a `drop`: where to), so a host can refuse one
    /// destination and allow another. The default does not look at them.
    ///
    /// # Errors
    /// The reason as a code.
    fn may_fire_with(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        _args: &[WriteArg],
    ) -> Result<(), WriteRefused> {
        self.may_fire(gesture, record)
    }

    /// The names of the lines of the context menu of `record` at this place: one per distinct action at the trigger `menu` (the name
    /// of an action is its command). The component opens its menu with these lines and sends the chosen one back as
    /// [`Gesture::menu_entry`]; it never sends `menu` without an entry when there are several (that is [`GESTURE_AMBIGUOUS`]). The
    /// default is no line: the host has no menu for the record (the component's own menu, if any, stays).
    fn menu_entries(&self, _record: Option<&str>) -> Vec<String> {
        Vec::new()
    }

    /// The lines of the context menu of `record` with their words, locks and what each asks first. The default turns the names of
    /// [`FormWrite::menu_entries`] into plain lines (word = name, not locked, asks nothing), so no adapter breaks.
    fn menu_lines(&self, record: Option<&str>) -> Vec<MenuLine> {
        self.menu_entries(record)
            .into_iter()
            .map(MenuLine::plain)
            .collect()
    }

    /// What the gesture asks of the reader first; `Ok(None)` = it runs at once (the default, so nothing changes for old hosts).
    ///
    /// # Errors
    /// The reason as a code, when the gesture may not be used now.
    fn ask_of(
        &self,
        _gesture: Gesture<'_>,
        _record: Option<&str>,
    ) -> Result<Option<CommandAsk>, WriteRefused> {
        Ok(None)
    }

    /// The gesture happened for `record` with `args` (named as the `args` of the slot in the contract). The host finds the
    /// `[[action]]` (this place, this trigger) and runs its command or opens its form. No channel name, no detour.
    ///
    /// The entry (`gesture.entry`) is the name of one line of the context menu, and only the slot `menu` has entries (no other
    /// trigger, also no `<part>-menu` slot, passes one). Several actions may carry the same name: the entry is the name of the
    /// menu line and every action with that name runs. Without an entry the host takes the one action of the place and trigger,
    /// and refuses with [`GESTURE_AMBIGUOUS`] when there are several.
    ///
    /// # Errors
    /// Refused by the host or the module (code and parameters, also `ask-unsupported`). Default: [`WriteRefused::unbound`].
    fn fire(
        &self,
        gesture: Gesture<'_>,
        _record: Option<&str>,
        _args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::unbound(gesture.trigger))
    }
}

/// Writes nothing: no channel may be used, every call is refused (`unsupported`).
#[derive(Clone, Copy, Debug, Default)]
pub struct NoWrite;

impl FormWrite for NoWrite {
    fn can(&self, _channel: &str, _record: Option<&str>) -> bool {
        false
    }

    fn send(
        &self,
        _channel: &str,
        _record: Option<&str>,
        _args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new(UNSUPPORTED))
    }
}

#[cfg(test)]
mod at_field_tests {
    use super::WriteRefused;

    #[test]
    fn a_refusal_at_a_field_carries_the_parameter_field() {
        let r = WriteRefused::at_field("name-taken", "name");
        assert_eq!(r.code, "name-taken");
        assert_eq!(r.params, [("field".to_owned(), "name".to_owned())]);
    }
}

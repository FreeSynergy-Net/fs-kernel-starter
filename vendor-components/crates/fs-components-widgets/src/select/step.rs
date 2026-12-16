//! The arrow keys of a closed select: Up chooses the option before the chosen one, Down the one after it (Open UI `select`, WAI-ARIA
//! APG select-only combobox), so a list of records can be walked without opening it. The ends stay where they are.
//!
//! Pattern: Value Object ([`Step`]: which way, and what it makes of a position) + Specification (the key that is a step).

use fs_components_core::keys::{Key, KeyEvent};

use super::model::State;

/// Which way along the options one key press goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    /// The option before the chosen one.
    Previous,
    /// The option after the chosen one.
    Next,
}

impl Step {
    /// The step a key press asks for; `None` when the key is no step (or a modifier is held).
    pub(super) fn of(event: &KeyEvent) -> Option<Self> {
        if event.shift || event.ctrl || event.alt {
            return None;
        }
        match event.key {
            Key::Up => Some(Self::Previous),
            Key::Down => Some(Self::Next),
            _ => None,
        }
    }

    /// The IRI of the option this step leads to from the chosen one (nothing chosen: the first for `Next`, the last for `Previous`);
    /// `None` at the end of the list or without options.
    pub(super) fn from(self, state: &State) -> Option<String> {
        let entries = state.entries();
        let at = state
            .chosen_one()
            .and_then(|iri| entries.iter().position(|e| e.iri == iri));
        let to = match (self, at) {
            (Self::Next, None) => 0,
            (Self::Previous, None) => entries.len().checked_sub(1)?,
            (Self::Next, Some(i)) => i + 1,
            (Self::Previous, Some(i)) => i.checked_sub(1)?,
        };
        entries.get(to).map(|e| e.iri.clone())
    }
}

#[cfg(test)]
mod tests {
    use fs_components_core::keys::{Key, KeyEvent};

    use super::Step;
    use crate::select::{Entry, Props, State};

    fn state(chosen: Option<&str>) -> State {
        let mut state = State::new(
            vec![
                Entry::new("urn:1", "One"),
                Entry::new("urn:2", "Two"),
                Entry::new("urn:3", "Three"),
            ],
            Props::default(),
        );
        if let Some(iri) = chosen {
            state.choose(iri);
        }
        state
    }

    #[test]
    fn down_and_up_walk_the_options_and_stop_at_the_ends() {
        assert_eq!(
            Step::Next.from(&state(Some("urn:1"))).as_deref(),
            Some("urn:2")
        );
        assert_eq!(
            Step::Previous.from(&state(Some("urn:3"))).as_deref(),
            Some("urn:2")
        );
        assert_eq!(Step::Next.from(&state(Some("urn:3"))), None);
        assert_eq!(Step::Previous.from(&state(Some("urn:1"))), None);
    }

    #[test]
    fn with_nothing_chosen_the_ends_are_entered() {
        assert_eq!(Step::Next.from(&state(None)).as_deref(), Some("urn:1"));
        assert_eq!(Step::Previous.from(&state(None)).as_deref(), Some("urn:3"));
    }

    #[test]
    fn only_the_plain_arrows_are_steps() {
        assert_eq!(Step::of(&KeyEvent::new(Key::Down)), Some(Step::Next));
        assert_eq!(Step::of(&KeyEvent::new(Key::Up)), Some(Step::Previous));
        assert_eq!(Step::of(&KeyEvent::new(Key::Enter)), None);
        let mut held = KeyEvent::new(Key::Down);
        held.ctrl = true;
        assert_eq!(Step::of(&held), None);
    }
}

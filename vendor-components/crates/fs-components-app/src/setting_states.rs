//! The states of a setting's element, told from the ruling of its entry (CUT-settings-new-shape §3.1).
//!
//! Pattern: Adapter – a ruling of `fs-settings` told to `HasState` of the component base. It stands here because
//! `fs-settings` is published to the registry and the component base is not; the element itself holds no `if`.

use fs_components_commands::TextKey;
use fs_components_form::capability::{Done, Told};
use fs_components_form::state::{Allowed, Aspect, HasState, Reason};
use fs_kernel_decision::{ReasonCode, Reasons, Ruling, Why};
use fs_settings::{
    DOES_NOT_FIT, EntryRuling, GLOBAL_ONLY, LOCKED, NO_RIGHT, RULES_NOT_KNOWN, SHIPPED,
    SettingEntry, SettingWhy,
};
use fs_types::contract_name::CheckedName;

/// §3.1 as data: every reason of `fs-settings` and the aspect it stands on. A code not listed (a rule from outside the
/// crate) closes the writing. The instance lock is a 403 on `Use`, so it draws `locked`.
const ASPECTS: [(ReasonCode, Aspect); 6] = [
    (LOCKED, Aspect::Use),
    (GLOBAL_ONLY, Aspect::Write),
    (NO_RIGHT, Aspect::Write),
    (SHIPPED, Aspect::Write),
    (DOES_NOT_FIT, Aspect::Value),
    (RULES_NOT_KNOWN, Aspect::Write),
];

fn aspect_of(why: &SettingWhy) -> Aspect {
    let code = why.code();
    ASPECTS
        .iter()
        .find(|(listed, _)| *listed == code)
        .map_or(Aspect::Write, |(_, aspect)| *aspect)
}

/// What `ruling` says about one aspect. `Nothing` stays nothing for every aspect: the element is hidden.
fn about(ruling: &Ruling<(), Reasons<SettingWhy>>, aspect: Aspect) -> Ruling<Allowed, Reason> {
    match ruling {
        Ruling::No(reasons) => reasons.iter().find(|why| aspect_of(why) == aspect).map_or(
            Ruling::Yes(Allowed),
            |why| {
                let text = TextKey::new(why.code().as_str());
                Ruling::No(Reason::new(why, text))
            },
        ),
        Ruling::Nothing => Ruling::Nothing,
        Ruling::NotYet(pending) if aspect == Aspect::Write => Ruling::NotYet(pending.clone()),
        Ruling::Yes(()) | Ruling::NotYet(_) => Ruling::Yes(Allowed),
    }
}

/// Pattern: Adapter – tells an element what a ruling on its setting means.
pub trait TellStates {
    /// Tells every aspect of `to`; the answers joined.
    fn tell_states(&self, to: &dyn HasState) -> Told;
}

impl TellStates for EntryRuling {
    fn tell_states(&self, to: &dyn HasState) -> Told {
        let tell = |aspect| to.tell(aspect, about(self.ruling(), aspect));
        [Aspect::Use, Aspect::Write, Aspect::Value]
            .into_iter()
            .fold(tell(Aspect::Show), |told, aspect| {
                told.and(tell(aspect), |a, b| if a == Done::Changed { a } else { b })
            })
    }
}

impl TellStates for SettingEntry {
    fn tell_states(&self, to: &dyn HasState) -> Told {
        self.writable().tell_states(to)
    }
}

#[cfg(test)]
mod tests;

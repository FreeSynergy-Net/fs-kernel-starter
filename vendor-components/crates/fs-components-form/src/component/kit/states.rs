//! The state rows: every listed state is told from outside and read back, and `withheld` is not inherited.
//!
//! Pattern: Template Method – the kit fixes the steps, the implementor gives the element.

use fs_kernel_decision::{NeedKey, Needed, Pending, Ruling};
use fs_types::BasicType;
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::{BasicKind, ValueKind, ValueKindName, Written};

use super::KitFault;
use crate::capability::{DraftAt, Told};
use crate::component::{Content, ShownValue};
use crate::state::{
    Allowed, Aspect, Decided, HasState, Holding, Interaction, Presence, Reason, StateName,
};

/// How the kit makes one state of the contract hold.
enum Row {
    Ruled(Aspect, Ruling<Allowed, Reason>),
    Sensed(Interaction, Presence),
    Hidden(Reason),
    Nothing,
}

/// The row of a contract word; `None` = not a word of the vocabulary.
fn row(word: &str) -> Option<Row> {
    let no = |aspect, status| Row::Ruled(aspect, Ruling::No(Reason::refused(status, "kit")));
    let on = |state| Row::Sensed(state, Presence::On);
    Some(match word {
        "hidden" => no(Aspect::Show, 409),
        "disabled" => no(Aspect::Use, 409),
        "unsupported" => no(Aspect::Use, 501),
        "locked" => no(Aspect::Use, 403),
        "readonly" => no(Aspect::Write, 403),
        "invalid" => no(Aspect::Value, 409),
        "busy" => Row::Ruled(
            Aspect::Use,
            Ruling::NotYet(Pending::missing(Needed::of(NeedKey::fixed("kit.answer")))),
        ),
        "withheld" => Row::Hidden(Reason::refused(403, "kit")),
        "hover" => on(Interaction::Hover),
        "focus" => on(Interaction::Focus),
        "cursor" => on(Interaction::Cursor),
        "pressed" => on(Interaction::Pressed),
        "editing" => on(Interaction::Editing),
        "selected" => on(Interaction::Selected),
        "current" => on(Interaction::Current),
        "checked" => on(Interaction::Checked),
        "expanded" => on(Interaction::Expanded),
        "collapsed" => Row::Sensed(Interaction::Expanded, Presence::Off),
        "open" => on(Interaction::Open),
        "required" => on(Interaction::Required),
        "invisible" => on(Interaction::Invisible),
        "default" => Row::Nothing,
        _ => return None,
    })
}

/// A value of the kind `text` with `content`, to tell a state row with.
fn sample(content: Content) -> Option<ShownValue> {
    let kind: &ValueKindName = BasicKind::of(BasicType::Text)?.name();
    Some(ShownValue {
        kind: kind.clone(),
        content,
    })
}

/// The host's yes about being there, being used and being written.
fn allow(element: &dyn HasState) {
    for aspect in [Aspect::Show, Aspect::Use, Aspect::Write] {
        let _told = element.tell(aspect, Ruling::Yes(Allowed));
    }
}

/// A fresh element, nobody had a say: it holds `hidden` and `readonly`, never `default`.
fn untold(element: &dyn HasState) -> Vec<KitFault> {
    [("hidden", true), ("readonly", true), ("default", false)]
        .into_iter()
        .filter_map(|(word, held)| Some((StateName::parse(word).ok()?, held)))
        .filter(|(name, held)| matches!(element.holds(name), Holding::No) == *held)
        .map(|(name, _)| KitFault::NotHeld(name))
        .collect()
}

/// A3.4: every state of the block's `listed` is told through its ruling and read back with its reason; `Nothing` on `Use`
/// gives `hidden`, never `disabled`. Give a FRESH element: first it is checked that an untold one allows nothing.
#[must_use]
pub fn check_states(element: &dyn HasState, listed: &[StateName]) -> Vec<KitFault> {
    let states = element.states();
    let mut faults = untold(element);
    allow(element);
    for name in listed {
        let Some(row) = row(name.as_str()) else {
            faults.push(KitFault::NotHeld(name.clone()));
            continue;
        };
        let told = match &row {
            Row::Ruled(aspect, ruling) => {
                let _told = element.tell(*aspect, ruling.clone());
                match ruling {
                    // `hidden` carries no reason: nothing is drawn that could say it
                    Ruling::No(reason) if *aspect != Aspect::Show => Some(reason.clone()),
                    _ => None,
                }
            }
            Row::Sensed(state, presence) => {
                let _told = states.sense(*state, *presence);
                None
            }
            Row::Hidden(reason) => {
                if let Some(value) = sample(Content::Withheld(reason.clone())) {
                    let _told = states.shown(&value);
                }
                Some(reason.clone())
            }
            Row::Nothing => None,
        };
        match element.holds(name) {
            Holding::No => faults.push(KitFault::NotHeld(name.clone())),
            Holding::Decided(decided) if told.is_some() && decided.reason() != told.as_ref() => {
                faults.push(KitFault::ReasonLost(name.clone()));
            }
            _ => {}
        }
        // take it back before the next row
        match row {
            Row::Ruled(aspect, _) => {
                let _told = element.tell(aspect, Ruling::Yes(Allowed));
            }
            Row::Sensed(state, _) => {
                let _told = states.sense(state, Presence::Off);
            }
            Row::Hidden(_) => {
                if let Some(value) = sample(Content::Missing) {
                    let _told = states.shown(&value);
                }
            }
            Row::Nothing => {}
        }
    }
    let _told = element.tell(Aspect::Use, Ruling::Nothing);
    let decided = states.decided();
    if !decided.iter().any(|d| matches!(d, Decided::Hidden))
        || decided.iter().any(|d| matches!(d, Decided::Disabled(_)))
    {
        faults.extend(StateName::parse("hidden").ok().map(KitFault::NotHeld));
    }
    let _told = element.tell(Aspect::Use, Ruling::Yes(Allowed));
    faults
}

/// A6.3: a withheld value makes `element` hold `withheld` with its reason, a value read again takes it away, and
/// `child` never inherits it.
#[must_use]
pub fn check_withheld(element: &dyn HasState, child: &dyn HasState) -> Vec<KitFault> {
    let (Ok(name), reason) = (StateName::parse("withheld"), Reason::refused(403, "kit")) else {
        return Vec::new();
    };
    let (Some(withheld), Some(shown)) = (
        sample(Content::Withheld(reason.clone())),
        sample(Content::Missing),
    ) else {
        return vec![KitFault::NotHeld(name)];
    };
    let mut faults = Vec::new();
    let _told = withheld.tell(element);
    match element.holds(&name) {
        Holding::Decided(decided @ Decided::Withheld(_)) => {
            if decided.reason() != Some(&reason) {
                faults.push(KitFault::ReasonLost(name.clone()));
            }
        }
        _ => faults.push(KitFault::NotHeld(name.clone())),
    }
    let _told = child.inherit(element);
    if !matches!(child.holds(&name), Holding::No) {
        faults.push(KitFault::NotHeld(name.clone()));
    }
    // allowed in every aspect, so that only `withheld` can refuse; an emptied draft is checked by no kind
    allow(element);
    if let Some(edits) = element.capabilities().edits {
        let at = DraftAt::default();
        let _told = edits.type_in(&at, &Written::new(""));
        if !matches!(edits.commit(&at), Told::No(_)) || edits.draft().kept(&at).is_none() {
            faults.push(KitFault::NotRefused(name.clone()));
        }
        let _told = edits.discard(&at);
    }
    let _told = shown.tell(element);
    if !matches!(element.holds(&name), Holding::No) {
        faults.push(KitFault::NotHeld(name));
    }
    faults
}

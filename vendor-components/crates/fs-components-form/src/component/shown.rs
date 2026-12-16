//! The value a component is told to show.
//!
//! Pattern: Composite – a leaf carries the canonical text of its kind, a whole carries its parts as shown values again.
//! Whether it may be written is not part of the value: that is a state, told through `HasState`.

use fs_types::BasicType;
use fs_types::value_kind::{Canonical, PartName, ValueKindName};

use super::ItemKey;
use crate::capability::{Listing, Picked, Told, both};
use crate::state::{HasState, Reason};

/// Pattern: Value Object – one value of one kind, checked at the edge by `ValueKind::check`.
#[derive(Clone, Debug)]
pub struct ShownValue {
    /// The kind of the value.
    pub kind: ValueKindName,
    /// What there is to show.
    pub content: Content,
}

/// Pattern: Composite – what there is to show. A closed set.
#[derive(Clone, Debug)]
pub enum Content {
    /// One checked leaf value.
    Leaf(Canonical),
    /// The parts of a whole.
    Whole(Vec<ShownPart>),
    /// A record held by its owner (a referred part).
    Referred(ItemKey),
    /// Several values (a part or field with more than one).
    Many(Vec<Content>),
    /// There is no value.
    Missing,
    /// There is a value, not for this reader (contract state `withheld`).
    Withheld(Reason),
}

/// Pattern: Value Object – one part of a shown whole.
#[derive(Clone, Debug)]
pub struct ShownPart {
    /// The name of the part in its whole.
    pub name: PartName,
    /// Its value.
    pub value: ShownValue,
}

impl ShownValue {
    /// The facts of the set this value shows: `Many`/`Referred` give the items, a `Leaf` of a choice the chosen. The ONE
    /// place that reads a value as a set (A6.1).
    #[must_use]
    pub fn listing(&self) -> Listing {
        let of_choice = self.kind.as_basic() == Some(BasicType::Choice);
        let mut items = Vec::new();
        let mut chosen = Vec::new();
        let values = match &self.content {
            Content::Many(values) => values.as_slice(),
            one => std::slice::from_ref(one),
        };
        for content in values {
            match content {
                Content::Referred(item) => items.push(item.clone()),
                Content::Leaf(value) if of_choice => {
                    chosen.extend(ItemKey::word(value.as_str()));
                }
                _ => {}
            }
        }
        // a value of a choice always says what is chosen, also "nothing"
        if of_choice {
            Listing::new(items).picked(Picked(chosen))
        } else {
            Listing::new(items)
        }
    }

    /// Tell `to` this value: its states take the withheld mark (`States::shown`), its capabilities the listing; the
    /// answers joined. The host calls it after `mount_value` and after every `refresh` (A6.3).
    pub fn tell(&self, to: &dyn HasState) -> Told {
        let states = to.states().shown(self);
        both(states, self.listing().tell(to))
    }
}

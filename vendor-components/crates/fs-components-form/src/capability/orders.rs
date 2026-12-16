//! Moving items.
//!
//! Pattern: Mixin over a State object – what is carried and where it may go lives in [`Order`]; the value is asked, the
//! component never decides.

use std::sync::{Arc, Mutex};

use super::{GroupKey, Listing, Told, done, lock};
use crate::component::{ItemKey, Mounted, ViewState};
use crate::form_write::{FormWrite, Gesture, WriteArg, WriteValue, arg, trigger};
use crate::key::{Key, KeyEvent};
use crate::roving;
use crate::state::Reason;

/// Pattern: Value Object – where a carried item would go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
    /// Into this group, if the set is grouped.
    pub group: Option<GroupKey>,
    /// Into this lane, if the set has a second grouping.
    pub lane: Option<GroupKey>,
    /// Before this item; `None` = at the end.
    pub before: Option<ItemKey>,
}

/// The arguments of the `drop` slot for `to`: the ONE place, for asking and for doing.
fn args(to: &Destination) -> Vec<WriteArg> {
    let into = |name: &str, key: &GroupKey| WriteArg {
        name: name.to_owned(),
        value: key.value().map_or(WriteValue::Clear, |value| {
            WriteValue::Text(value.as_str().to_owned())
        }),
    };
    let column = to.group.iter().map(|key| into(arg::COLUMN, key));
    let lane = to.lane.iter().map(|key| into(arg::LANE, key));
    let before = to.before.iter();
    column
        .chain(lane)
        .chain(before.map(|item| WriteArg::text(arg::BEFORE, &item.as_text())))
        .collect()
}

/// Pattern: State – the order of a set and the drag lifecycle, written once for every component. Whether it may go is asked
/// with `FormWrite::may_fire_with` (trigger `drop`), putting it fires `drop`, both with the same arguments: there is no own
/// "may" port. A move in time (`start`/`end` of a timeline's `drop`) is not here: it stays with `OnTimeline`.
pub struct Order {
    sink: Arc<dyn FormWrite>,
    carry: Mutex<Carry>,
}

/// What [`Order`] keeps.
#[derive(Default)]
struct Carry {
    items: Vec<ItemKey>,
    /// What is carried, and the item it stands before for the keyboard move (`None` = the end).
    held: Option<(ItemKey, Option<ItemKey>)>,
}

impl Order {
    /// An order with nothing carried.
    pub fn new(sink: Arc<dyn FormWrite>) -> Self {
        Self {
            sink,
            carry: Mutex::new(Carry::default()),
        }
    }

    /// Take the items of `listing`: a carried item that vanished is dropped (carry cancelled, nothing sent).
    pub fn renew(&self, listing: &Listing) -> Told {
        let mut carry = lock(&self.carry);
        carry.items = listing.items().to_vec();
        let gone = carry
            .held
            .as_ref()
            .is_some_and(|(item, _)| !listing.items().contains(item));
        if gone {
            carry.held = None;
        }
        done(gone)
    }

    /// What is carried now.
    pub fn carried(&self) -> Option<ItemKey> {
        lock(&self.carry)
            .held
            .as_ref()
            .map(|(item, _)| item.clone())
    }

    /// Start carrying `item`.
    pub fn lift(&self, item: &ItemKey) -> Told {
        let mut carry = lock(&self.carry);
        let Some(at) = carry.items.iter().position(|held| held == item) else {
            return Told::No(Reason::refused(404, "item-not-here"));
        };
        if carry.held.as_ref().is_some_and(|(held, _)| held == item) {
            return done(false);
        }
        let before = carry.items.get(at + 1).cloned();
        carry.held = Some((item.clone(), before));
        done(true)
    }

    /// May the carried item go to `to`? A `No` is what the refusal shows.
    pub fn may_go(&self, to: &Destination) -> Told {
        let Some(item) = self.carried() else {
            return Told::Nothing;
        };
        match self.sink.may_fire_with(
            Gesture::new(trigger::DROP),
            Some(&item.as_text()),
            &args(to),
        ) {
            Ok(()) => done(false),
            Err(refused) => Told::No(Reason::of_write(&refused)),
        }
    }

    /// Put it there.
    pub fn put(&self, to: &Destination) -> Told {
        let Some(item) = self.carried() else {
            return Told::Nothing;
        };
        let sent = self.sink.fire(
            Gesture::new(trigger::DROP),
            Some(&item.as_text()),
            &args(to),
        );
        lock(&self.carry).held = None;
        match sent {
            Ok(_) => done(true),
            Err(refused) => Told::No(Reason::of_write(&refused)),
        }
    }

    /// Put it back.
    pub fn cancel(&self) -> Told {
        done(lock(&self.carry).held.take().is_some())
    }

    /// The keyboard move.
    pub fn key(&self, key: KeyEvent) -> Told {
        let (item, before, others) = {
            let carry = lock(&self.carry);
            let Some((item, before)) = carry.held.clone() else {
                return Told::Nothing;
            };
            let others: Vec<ItemKey> = carry
                .items
                .iter()
                .filter(|held| **held != item)
                .cloned()
                .collect();
            (item, before, others)
        };
        let at = before
            .as_ref()
            .and_then(|before| others.iter().position(|held| held == before))
            .unwrap_or(others.len());
        let to = match key.key {
            Key::Enter | Key::Space | Key::Activate => {
                return self.put(&Destination {
                    group: None,
                    lane: None,
                    before,
                });
            }
            Key::Escape => return self.cancel(),
            // one place more than the others: behind the last; at an end it stays
            Key::Up | Key::Down | Key::Left | Key::Right | Key::Home | Key::End => {
                roving::along(others.len() + 1, Some(at), key.key).unwrap_or(at)
            }
            _ => return Told::Nothing,
        };
        lock(&self.carry).held = Some((item, others.get(to).cloned()));
        done(to != at)
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        // a carry ends with its component; the order itself is the module's data
        ViewState::EMPTY
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, _view: &ViewState) -> Told {
        Told::Nothing
    }
}

/// Pattern: Mixin over a State object – ordering by drag or keys.
pub trait Orders: Mounted {
    /// The ONE accessor a component writes.
    fn order(&self) -> &Order;

    /// Start carrying `item`.
    fn lift(&self, item: &ItemKey) -> Told {
        self.order().lift(item)
    }

    /// Put the carried item at `to`.
    fn put(&self, to: &Destination) -> Told {
        self.order().put(to)
    }

    /// Put it back.
    fn cancel(&self) -> Told {
        self.order().cancel()
    }
}

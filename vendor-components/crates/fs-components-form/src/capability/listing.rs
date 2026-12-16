//! One read of a set, told to a mounted component.
//!
//! Pattern: Value Object (Builder) + Tell, don't ask – the facts of one read of a set are ONE object; it tells the mounted
//! handle, whose [`Capabilities`](super::Capabilities) (Extension Object) tell each state struct its part. A component's
//! refresh body never touches a state struct (cut Addendum 6, A6.1).

use std::collections::HashMap;

use fs_types::TimeSpan;

use super::{Edge, GroupKey, Picked, Told};
use crate::component::ItemKey;
use crate::state::HasState;

/// Pattern: Value Object (Builder) – the facts of one read of a set: the items in order and, where the set has them,
/// groups, times, edges and the choice.
#[derive(Clone, Debug, Default)]
pub struct Listing {
    items: Vec<ItemKey>,
    heads: Vec<GroupKey>,
    member_of: HashMap<ItemKey, GroupKey>,
    spans: HashMap<ItemKey, TimeSpan>,
    edges: Vec<Edge>,
    picked: Option<Picked>,
}

impl Listing {
    /// A read of `items`, in order, and nothing else.
    #[must_use]
    pub fn new(items: Vec<ItemKey>) -> Self {
        Self {
            items,
            ..Self::default()
        }
    }

    /// The group heads, in order, and which item belongs to which.
    #[must_use]
    pub fn grouped(mut self, heads: Vec<GroupKey>, member_of: HashMap<ItemKey, GroupKey>) -> Self {
        self.heads = heads;
        self.member_of = member_of;
        self
    }

    /// The time of each dated item; an item without one is undated.
    #[must_use]
    pub fn timed(mut self, spans: HashMap<ItemKey, TimeSpan>) -> Self {
        self.spans = spans;
        self
    }

    /// The edges between the items.
    #[must_use]
    pub fn linked(mut self, edges: Vec<Edge>) -> Self {
        self.edges = edges;
        self
    }

    /// The choice this read brings. Not called (the default) = this read says nothing about the choice (it is view
    /// state, e.g. the active tab): it is kept.
    #[must_use]
    pub fn picked(mut self, picked: Picked) -> Self {
        self.picked = Some(picked);
        self
    }

    /// The items in order.
    #[must_use]
    pub fn items(&self) -> &[ItemKey] {
        &self.items
    }

    /// The group heads in order.
    #[must_use]
    pub fn heads(&self) -> &[GroupKey] {
        &self.heads
    }

    /// Which item belongs to which group.
    #[must_use]
    pub fn member_of(&self) -> &HashMap<ItemKey, GroupKey> {
        &self.member_of
    }

    /// The time of each dated item.
    #[must_use]
    pub fn spans(&self) -> &HashMap<ItemKey, TimeSpan> {
        &self.spans
    }

    /// The edges.
    #[must_use]
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    /// The choice, if this read brings one.
    #[must_use]
    pub fn chosen(&self) -> Option<&Picked> {
        self.picked.as_ref()
    }

    /// Tell `to`: every capability it reports takes its part; the answers are joined with `Ruling::and`.
    pub fn tell(&self, to: &dyn HasState) -> Told {
        to.capabilities().renew(self)
    }
}

/// Pattern: Interface – a widget model says what set it shows (the edge from the model to the facts, written once per
/// model).
pub trait Listed {
    /// The facts of the set this model shows.
    fn listing(&self) -> Listing;
}

//! Items in groups.
//!
//! Pattern: Mixin over a State object – heads, membership, folding and counts live in [`Grouping`]. Limits and lane plans
//! are board-only and not here.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use fs_types::BasicType;
use fs_types::value_kind::{BasicKind, Canonical, ValueKind, Written};

use super::{Listing, Told, done, lock};
use crate::component::{ItemKey, Mounted, ViewState};

/// Pattern: Value Object – the identity of one group head: the value of the grouping part (a status word, a person, a
/// day); `None` is the group "without a value".
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GroupKey(Option<Canonical>);

impl GroupKey {
    /// The group of `value`.
    pub fn new(value: Option<Canonical>) -> Self {
        Self(value)
    }

    /// The value of the head.
    pub fn value(&self) -> Option<&Canonical> {
        self.0.as_ref()
    }
}

/// Pattern: Value Object – how many items a group has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupCount {
    /// Shown now.
    pub shown: usize,
    /// There but not shown.
    pub hidden: usize,
}

/// What a [`Listing`] brings to [`Grouping`]: the heads in order and the group of each item.
#[derive(Default)]
struct Shape {
    heads: Vec<GroupKey>,
    member_of: HashMap<ItemKey, GroupKey>,
}

/// Pattern: State – the groups of a set, written once for every component.
pub struct Grouping {
    shape: Mutex<Shape>,
    collapsed: Mutex<HashSet<GroupKey>>,
}

impl Default for Grouping {
    fn default() -> Self {
        Self::new()
    }
}

impl Grouping {
    /// No groups yet, all open; the heads come only through [`Grouping::renew`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            shape: Mutex::new(Shape::default()),
            collapsed: Mutex::new(HashSet::new()),
        }
    }

    /// Take the heads and membership of `listing` (replaced); the collapsed set is kept whole, also for heads that
    /// vanished (view state is never lost; a vanished head counts 0).
    pub fn renew(&self, listing: &Listing) -> Told {
        let mut shape = lock(&self.shape);
        let changed = shape.heads != listing.heads() || &shape.member_of != listing.member_of();
        shape.heads = listing.heads().to_vec();
        shape.member_of.clone_from(listing.member_of());
        done(changed)
    }

    /// The heads in order.
    pub fn heads(&self) -> Vec<GroupKey> {
        lock(&self.shape).heads.clone()
    }

    /// The group of `item`.
    pub fn group_of(&self, item: &ItemKey) -> Option<GroupKey> {
        lock(&self.shape).member_of.get(item).cloned()
    }

    /// The count of `group`.
    pub fn count(&self, group: &GroupKey) -> GroupCount {
        let members = lock(&self.shape)
            .member_of
            .values()
            .filter(|of| *of == group)
            .count();
        if lock(&self.collapsed).contains(group) {
            GroupCount {
                shown: 0,
                hidden: members,
            }
        } else {
            GroupCount {
                shown: members,
                hidden: 0,
            }
        }
    }

    /// Close `group`.
    pub fn collapse(&self, group: &GroupKey) -> Told {
        done(lock(&self.collapsed).insert(group.clone()))
    }

    /// Open `group`.
    pub fn expand(&self, group: &GroupKey) -> Told {
        done(lock(&self.collapsed).remove(group))
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        let mut collapsed: Vec<GroupKey> = lock(&self.collapsed).iter().cloned().collect();
        collapsed.sort();
        let mut view = ViewState::EMPTY;
        for group in collapsed {
            // the head's own canonical value; the group without a value has a key of its own
            match group.0 {
                Some(value) => view.push("collapsed", value.as_str()),
                None => view.push("collapsed-none", ""),
            }
        }
        view
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, view: &ViewState) -> Told {
        let collapsed: HashSet<GroupKey> = view
            .entries()
            .into_iter()
            .filter_map(|(key, text)| match key.as_str() {
                "collapsed" => BasicKind::of(BasicType::Text)
                    .and_then(|kind| kind.check(&Written::new(&text)).ok())
                    .map(|value| GroupKey(Some(value))),
                "collapsed-none" => Some(GroupKey(None)),
                _ => None,
            })
            .collect();
        let mut held = lock(&self.collapsed);
        let changed = *held != collapsed;
        *held = collapsed;
        done(changed)
    }
}

/// Pattern: Mixin over a State object – grouping.
pub trait Groups: Mounted {
    /// The ONE accessor a component writes.
    fn grouping(&self) -> &Grouping;

    /// Close `group`.
    fn collapse(&self, group: &GroupKey) -> Told {
        self.grouping().collapse(group)
    }

    /// Open `group`.
    fn expand(&self, group: &GroupKey) -> Told {
        self.grouping().expand(group)
    }
}

//! Edges between items.
//!
//! Pattern: Mixin over a State object – parent/child and depends-on live in [`Edges`], with the refusal of a cycle.

use std::collections::HashSet;
use std::sync::Mutex;

use fs_kernel_decision::Ruling;
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use super::{Listing, Told, done, lock};
use crate::component::{ItemKey, Mounted, ViewState, word_name};
use crate::state::Reason;

word_name!(
    /// The kind of a link (the relation words of RFC 9253).
    LinkKind
);

/// Pattern: Value Object – one edge.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Edge {
    /// From this item.
    pub from: ItemKey,
    /// To this item.
    pub to: ItemKey,
    /// What the edge means.
    pub kind: LinkKind,
}

/// Pattern: State – the edges of a set; the refusal of a cycle is written once, here.
pub struct Edges {
    edges: Mutex<Vec<Edge>>,
}

impl Default for Edges {
    fn default() -> Self {
        Self::new()
    }
}

impl Edges {
    /// No edges yet; they come only through [`Edges::renew`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            edges: Mutex::new(Vec::new()),
        }
    }

    /// Take the edges of `listing` (replaced: the module's data is the truth; the cycle refusal stays on `link` only).
    pub fn renew(&self, listing: &Listing) -> Told {
        let mut edges = lock(&self.edges);
        let changed = edges.as_slice() != listing.edges();
        *edges = listing.edges().to_vec();
        done(changed)
    }

    /// Every edge that starts or ends at `item`.
    pub fn of(&self, item: &ItemKey) -> Vec<Edge> {
        lock(&self.edges)
            .iter()
            .filter(|edge| &edge.from == item || &edge.to == item)
            .cloned()
            .collect()
    }

    /// Add `edge`; a cycle is a `No`.
    pub fn link(&self, edge: &Edge) -> Told {
        let mut edges = lock(&self.edges);
        if edges.contains(edge) {
            return done(false);
        }
        if reaches(&edges, &edge.to, &edge.from, &edge.kind) {
            return Told::No(Reason::refused(409, "link-cycle"));
        }
        edges.push(edge.clone());
        done(true)
    }

    /// Take `edge` away.
    pub fn unlink(&self, edge: &Edge) -> Told {
        let mut edges = lock(&self.edges);
        let before = edges.len();
        edges.retain(|held| held != edge);
        done(edges.len() != before)
    }

    /// Go along `edge`: the answer is the other end.
    pub fn follow(&self, edge: &Edge) -> Ruling<ItemKey, Reason> {
        if lock(&self.edges).contains(edge) {
            Ruling::Yes(edge.to.clone())
        } else {
            Ruling::Nothing
        }
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        // the edges are the module's data, there is no view state
        ViewState::EMPTY
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, _view: &ViewState) -> Told {
        Told::Nothing
    }
}

/// Whether `to` is reached from `from` along edges of `kind` (also when they are the same item).
fn reaches(edges: &[Edge], from: &ItemKey, to: &ItemKey, kind: &LinkKind) -> bool {
    let mut seen = HashSet::new();
    let mut open = vec![from];
    while let Some(at) = open.pop() {
        if at == to {
            return true;
        }
        if seen.insert(at) {
            open.extend(
                edges
                    .iter()
                    .filter(|edge| &edge.from == at && &edge.kind == kind)
                    .map(|edge| &edge.to),
            );
        }
    }
    false
}

/// Pattern: Mixin over a State object – linked items.
pub trait Links: Mounted {
    /// The ONE accessor a component writes.
    fn edges(&self) -> &Edges;

    /// Add `edge`.
    fn link(&self, edge: &Edge) -> Told {
        self.edges().link(edge)
    }

    /// Follow `edge`.
    fn follow(&self, edge: &Edge) -> Ruling<ItemKey, Reason> {
        self.edges().follow(edge)
    }
}

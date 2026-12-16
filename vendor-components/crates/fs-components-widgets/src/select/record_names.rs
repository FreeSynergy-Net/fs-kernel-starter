//! The records of a source as the named children of a frame (`from = "records"`): each record is a name, choosing one is the same
//! choice a `select` makes, into the page scope.
//!
//! Pattern: Adapter — the choice of a select ([`NamedChildren`] on one side, `Choice` on the other); no drawing and no behaviour of
//! its own: `scope`, `at-start` and `after-removal` of the place at `names` work as they do for the dropdown.

use std::sync::Arc;

use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::DrawCtx;
use fs_components_core::named_children::{Named, NamedChildren};
use fs_components_core::page_scope::PageScope;

use super::choice::Choice;
use super::form_create::entries_of;
use super::from_rows::{choice_of, wait_of};
use super::model::{Props, Wait};

/// The lock code of a frame whose names are records and that has not exactly one child for them.
pub const ONE_CHILD: &str = "frame-records-one-child";

/// The records of a source as names; the key of a name is the IRI of the record.
pub struct RecordNames {
    choice: Choice,
    ctx: DrawCtx,
}

impl RecordNames {
    /// The names over the rows of `input`; `ctx` is that of the place at `names`, `scope` the page scope of the host.
    pub fn new(input: &FormInput, ctx: &DrawCtx, scope: &Arc<dyn PageScope>) -> Self {
        Self {
            choice: choice_of(input, ctx, scope, Props::default(), false),
            ctx: ctx.clone(),
        }
    }

    /// New rows: the names change, the choice stays where it is still a record. While the source is read (or failed) the names and
    /// the choice stay and the scope is not touched.
    pub fn refresh(&self, input: &FormInput) {
        match wait_of(input) {
            Wait::Ready => self.choice.set_entries(entries_of(input, &self.ctx)),
            wait => self.choice.set_wait(wait),
        }
    }

    /// Why a frame with this many children for the chosen record cannot be drawn (`None`: it can).
    #[must_use]
    pub fn lock_for(children: usize) -> Option<&'static str> {
        (children != 1).then_some(ONE_CHILD)
    }
}

impl std::fmt::Debug for RecordNames {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RecordNames")
            .field("scope", &self.choice.scope_name())
            .finish_non_exhaustive()
    }
}

impl NamedChildren for RecordNames {
    fn names(&self) -> Vec<Named> {
        let state = self.choice.slot();
        state
            .entries()
            .iter()
            .map(|e| Named::new(e.iri.as_str(), e.label.as_str()))
            .collect()
    }

    fn chosen(&self) -> Option<String> {
        self.choice.slot().chosen_one()
    }

    fn choose(&self, key: Option<&str>) {
        match key {
            Some(iri) => {
                self.choice.choose(iri);
            }
            None => self.choice.clear(),
        }
    }
}

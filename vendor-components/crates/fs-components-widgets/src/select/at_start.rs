//! What the select chooses when it starts and nothing is chosen (the attribute `at-start` of the block `select`).
//!
//! Pattern: Strategy — one trait, one object per way (`none`, `first`); a new way is a new object and one line in [`kinds`], the
//! select and its state never ask which way it is. Unknown words fall back to the default, [`Unchosen`].
//!
//! The way is asked ONCE: at the first ready reading that has options (`Start`). What happens to a choice later is `after-removal`.

use std::fmt::Debug;
use std::sync::Arc;

use super::model::Entry;
use super::view::Select;

/// The word of the way that is used when the attribute is not set (or not known).
pub const DEFAULT: &str = "none";

/// The way the select chooses when it starts (Strategy).
pub trait AtStart: Debug + Send + Sync {
    /// The word of the attribute `at-start`.
    fn name(&self) -> &'static str;

    /// The IRI to choose out of `options` (at least one) while the select has no choice; `held` is what the page scope says.
    fn pick(&self, held: Option<&str>, options: &[Entry]) -> Option<String>;
}

/// `none`: nothing is chosen; the person chooses.
#[derive(Clone, Copy, Debug, Default)]
pub struct Unchosen;

impl AtStart for Unchosen {
    fn name(&self) -> &'static str {
        "none"
    }

    fn pick(&self, _held: Option<&str>, _options: &[Entry]) -> Option<String> {
        None
    }
}

/// `first`: the first option; a choice the page scope already holds is taken instead (never chosen over).
#[derive(Clone, Copy, Debug, Default)]
pub struct FirstRecord;

impl AtStart for FirstRecord {
    fn name(&self) -> &'static str {
        "first"
    }

    fn pick(&self, held: Option<&str>, options: &[Entry]) -> Option<String> {
        let wanted = options
            .iter()
            .find(|o| held.is_none_or(|held| o.iri == held));
        wanted.map(|o| o.iri.clone())
    }
}

/// Every way there is: a new way is added here, nowhere else.
fn kinds() -> [Arc<dyn AtStart>; 2] {
    [Arc::new(Unchosen), Arc::new(FirstRecord)]
}

/// The way with this word; an unknown word gives the default way ([`DEFAULT`]).
#[must_use]
pub fn at_start_named(word: &str) -> Arc<dyn AtStart> {
    kinds()
        .into_iter()
        .find(|k| k.name() == word.trim())
        .unwrap_or_else(|| Arc::new(Unchosen))
}

/// The start of one select: the way, and whether it was already asked.
#[derive(Clone, Debug)]
pub(super) struct Start {
    way: Arc<dyn AtStart>,
    done: bool,
}

impl Default for Start {
    fn default() -> Self {
        Self {
            way: Arc::new(Unchosen),
            done: false,
        }
    }
}

impl Start {
    pub(super) fn set_way(&mut self, way: Arc<dyn AtStart>) {
        self.way = way;
    }

    pub(super) fn done(&self) -> bool {
        self.done
    }

    pub(super) fn mark_done(&mut self) {
        self.done = true;
    }

    /// The first call is the start: what to choose, unless there is a choice already. Every later call says nothing.
    pub(super) fn take(
        &mut self,
        has_choice: bool,
        held: Option<&str>,
        options: &[Entry],
    ) -> Option<String> {
        if std::mem::replace(&mut self.done, true) || has_choice {
            return None;
        }
        self.way.pick(held, options)
    }
}

impl Select {
    /// What is chosen at the start (attribute `at-start`: `none` by default, or `first`); set it before [`Self::scope`]. The choice
    /// is written to the page scope like a choice of the person; `on_change` is not called (the person did nothing).
    #[must_use]
    pub fn at_start(self, way: Arc<dyn AtStart>) -> Self {
        self.slot().set_at_start(way);
        self
    }
}

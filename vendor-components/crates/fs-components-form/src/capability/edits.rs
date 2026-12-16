//! Changing values.
//!
//! Pattern: Mixin over a State object – what was typed, kept and refused lives in [`Draft`]. Whether it may be written is a
//! state: [`Edits::commit`] asks the element's own `States`, once for every component.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::{Canonical, PartName, ValueKind, Written};

use super::{Done, Told, done, lock};
use crate::component::{ItemKey, ViewState};
use crate::form_write::{FormWrite, WriteArg, WriteValue, arg, channel};
use crate::state::{HasState, Reason};

/// Pattern: Value Object – which value of the component a draft is about.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct DraftAt {
    /// Of this record; `None` = the one shown or a new one.
    pub item: Option<ItemKey>,
    /// This part of a whole; `None` = the whole value.
    pub part: Option<PartName>,
}

/// Pattern: State – the drafts of a component; it keeps them over a rebuild, writes, and reads again after an accept. A
/// problem is what `ValueKind::check` says: no check is copied.
pub struct Draft {
    kind: Arc<dyn ValueKind>,
    sink: Arc<dyn FormWrite>,
    kept: Mutex<HashMap<DraftAt, Written>>,
}

impl Draft {
    /// No draft yet, for values of `kind`.
    pub fn new(kind: Arc<dyn ValueKind>, sink: Arc<dyn FormWrite>) -> Self {
        Self {
            kind,
            sink,
            kept: Mutex::new(HashMap::new()),
        }
    }

    /// The reader typed.
    pub fn type_in(&self, at: &DraftAt, typed: &Written) -> Told {
        let mut kept = self
            .kept
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if kept
            .get(at)
            .is_some_and(|old| old.as_str() == typed.as_str())
        {
            return Told::Yes(Done::Unchanged);
        }
        kept.insert(at.clone(), typed.clone());
        Told::Yes(Done::Changed)
    }

    /// What is kept at `at`.
    pub fn kept(&self, at: &DraftAt) -> Option<Written> {
        self.kept
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(at)
            .cloned()
    }

    /// Why what is kept is not a value of its kind.
    pub fn problem(&self, at: &DraftAt) -> Option<TypeProblem> {
        self.checked(at, &self.kept(at)?).err()
    }

    /// The canonical text of `typed` at `at`, as the kind says it.
    fn checked(&self, at: &DraftAt, typed: &Written) -> Result<Canonical, TypeProblem> {
        match &at.part {
            // a part of a whole checks itself; a part the kind does not have is no leaf of it
            Some(name) => self
                .kind
                .parts()
                .iter()
                .find(|part| part.name() == name)
                .ok_or(TypeProblem::NotALeaf)?
                .check(typed),
            None => self.kind.check(typed),
        }
    }

    /// Write it, as the canonical text of its kind.
    pub fn commit(&self, at: &DraftAt) -> Told {
        let Some(typed) = self.kept(at) else {
            return Told::Nothing;
        };
        // emptied = the value goes (`WriteValue::Clear`); whether it may is the module's say
        let value = if typed.as_str().is_empty() {
            WriteValue::Clear
        } else {
            let Ok(canonical) = self.checked(at, &typed) else {
                return Told::No(Reason::refused(409, "invalid-value"));
            };
            WriteValue::Text(canonical.as_str().to_owned())
        };
        let changed = WriteArg {
            name: at
                .part
                .as_ref()
                .map_or(arg::VALUE, |part| part.as_str())
                .to_owned(),
            value,
        };
        let record = at.item.as_ref().map(ItemKey::as_text);
        match self
            .sink
            .send(channel::CHANGE, record.as_deref(), &[changed])
        {
            // accepted: the draft goes, the host reads the value again
            Ok(_) => self.discard(at),
            Err(refused) => Told::No(Reason::of_write(&refused)),
        }
    }

    /// Drop it.
    pub fn discard(&self, at: &DraftAt) -> Told {
        let gone = self
            .kept
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(at)
            .is_some();
        Told::Yes(if gone { Done::Changed } else { Done::Unchanged })
    }

    /// The view state, to be handed to another component.
    pub fn keep(&self) -> ViewState {
        let mut drafts: Vec<(String, DraftAt, Written)> = lock(&self.kept)
            .iter()
            .map(|(at, typed)| (format!("{at:?}"), at.clone(), typed.clone()))
            .collect();
        drafts.sort_by(|a, b| a.0.cmp(&b.0));
        let mut view = ViewState::EMPTY;
        for (_, at, typed) in drafts {
            if let Some(item) = &at.item {
                view.push_item("draft", item);
            }
            if let Some(part) = &at.part {
                view.push("draft-part", part.as_str());
            }
            // the text closes one draft
            view.push("draft-text", typed.as_str());
        }
        view
    }

    /// Take over the view state another component kept.
    pub fn take_over(&self, view: &ViewState) -> Told {
        let mut drafts = HashMap::new();
        let mut at = DraftAt::default();
        for (key, text) in view.entries() {
            match key.as_str() {
                "draft-part" => at.part = PartName::parse(&text).ok(),
                "draft-text" => {
                    drafts.insert(std::mem::take(&mut at), Written::new(&text));
                }
                other => at.item = ItemKey::kept("draft", other, &text),
            }
        }
        let mut kept = lock(&self.kept);
        let changed = *kept != drafts;
        *kept = drafts;
        done(changed)
    }
}

/// Pattern: Mixin over a State object – editing.
pub trait Edits: HasState {
    /// The ONE accessor a component writes.
    fn draft(&self) -> &Draft;

    /// The reader typed.
    fn type_in(&self, at: &DraftAt, typed: &Written) -> Told {
        self.draft().type_in(at, typed)
    }

    /// Write the draft, unless the states forbid it ([`crate::state::States::writable`]): then nothing is sent and the
    /// draft stays.
    fn commit(&self, at: &DraftAt) -> Told {
        match self.states().writable() {
            Told::Yes(_) => self.draft().commit(at),
            refused => refused,
        }
    }

    /// Drop the draft.
    fn discard(&self, at: &DraftAt) -> Told {
        self.draft().discard(at)
    }
}

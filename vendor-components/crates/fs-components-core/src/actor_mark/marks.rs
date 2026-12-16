//! The registry of the kinds and the mark of one record.
//!
//! Pattern: Registry (key to [`ActorKindMark`]) + Value Object ([`Mark`]).

use std::collections::HashMap;
use std::sync::LazyLock;

use fs_components_mf2::{Source, language_files};
use fs_kernel_registry::Registry;

use super::kinds::{ActorKindMark, Ai, KindKey, Unnamed, Unreadable};
use crate::form_read::FormRow;
use crate::form_view::DrawCtx;
use crate::icon_named::IconName;

/// The channel of `rows` and `single-record` that carries the kind of actor (0 or 1 value).
pub const MARK: &str = "mark";

/// The words the kinds bring, as language files.
pub const TEXTS: &[Source] = language_files!("texts/en.mf2", "texts/de.mf2");

/// What is shown beside a name: a word and a symbol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    word: String,
    icon: IconName,
}

impl Mark {
    /// The word, in the language of the reader.
    #[must_use]
    pub fn word(&self) -> &str {
        &self.word
    }

    /// The symbol.
    #[must_use]
    pub fn icon(&self) -> IconName {
        self.icon
    }

    /// `name` and the word in one text, only for a control of the toolkit that takes nothing but a text.
    #[must_use]
    pub fn named(&self, name: &str) -> String {
        format!("{name} ({})", self.word)
    }

    /// The mark of the record `row`: from its channel [`MARK`]; none only when nothing stands there. The word is the host's sentence
    /// for the kind, else the kind's own; a value that is no kind key is marked as [`Unreadable`].
    #[must_use]
    pub fn of(row: &FormRow, ctx: &DrawCtx) -> Option<Self> {
        let value = row.get(MARK)?;
        Some(match KindKey::parse(value) {
            Some(key) => ActorMarks::standard().mark(&key, ctx),
            None => Self {
                word: Unreadable.own_word(&ctx.locale),
                icon: Unreadable.icon(),
            },
        })
    }
}

/// The marks of the records of a source, by row key: what a list keeps to draw them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks(HashMap<String, Mark>);

impl Marks {
    /// The marks of the marked records among `rows`.
    #[must_use]
    pub fn of(rows: &[FormRow], ctx: &DrawCtx) -> Self {
        Self(
            rows.iter()
                .filter_map(|r| Mark::of(r, ctx).map(|mark| (r.key.clone(), mark)))
                .collect(),
        )
    }

    /// The mark of the record `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Mark> {
        self.0.get(key)
    }
}

/// The kinds of actor that have an object of their own.
pub struct ActorMarks(Registry<dyn ActorKindMark>);

static STANDARD: LazyLock<ActorMarks> = LazyLock::new(|| {
    let mut kinds = ActorMarks(Registry::new());
    let all: [Box<dyn ActorKindMark>; 1] = [Box::new(Ai)];
    for kind in all {
        let taken = kinds.0.register(kind).is_err();
        debug_assert!(!taken, "two kinds under one key");
    }
    kinds
});

impl ActorMarks {
    /// The kinds this build knows.
    #[must_use]
    pub fn standard() -> &'static Self {
        &STANDARD
    }

    /// The mark of the kind `key`.
    #[must_use]
    pub fn mark(&self, key: &KindKey, ctx: &DrawCtx) -> Mark {
        let unnamed = Unnamed(key);
        let kind: &dyn ActorKindMark = match self.0.get(key.as_str()) {
            Some(kind) => kind,
            None => &unnamed,
        };
        let id = key.text_id();
        let said = (ctx.say)(&id);
        Mark {
            word: if said == id {
                kind.own_word(&ctx.locale)
            } else {
                said
            },
            icon: kind.icon(),
        }
    }
}

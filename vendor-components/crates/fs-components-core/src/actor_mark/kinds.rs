//! The key of a kind of actor and the objects that show a kind.
//!
//! Pattern: Value Object ([`KindKey`]) + Strategy ([`ActorKindMark`]).

use fs_components_mf2::Mf2Texts;
use fs_components_words::Locale;
use fs_kernel_registry::Keyed;

use super::TEXTS;
use crate::icon_named::IconName;

/// The key of a kind of actor as it arrives on the wire, `<package>.<name>` (`core.ai`). A text that is no key is no kind: no kind and
/// no word is ever guessed from a free text (it is marked as [`Unreadable`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindKey(String);

impl KindKey {
    /// The key written in `text`; `None` when it is not two or more words of `a-z`, `0-9` and `-` joined by dots.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let word = |w: &str| {
            !w.is_empty()
                && w.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        };
        (text.contains('.') && text.split('.').all(word)).then(|| Self(text.to_owned()))
    }

    /// The key as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The id of the sentence that names the kind (`actor-kind.core.ai`), the text key of the actor-kind catalog.
    #[must_use]
    pub fn text_id(&self) -> String {
        format!("actor-kind.{}", self.0)
    }
}

/// Pattern: Strategy – how one kind of actor shows itself.
pub trait ActorKindMark: Keyed + Send + Sync {
    /// The symbol of the kind.
    fn icon(&self) -> IconName;

    /// The words the component brings for the kind, used when the host has no sentence for it.
    fn own_word(&self, locale: &Locale) -> String;
}

/// An artificial intelligence (`core.ai`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Ai;

impl Keyed for Ai {
    fn key(&self) -> &'static str {
        "core.ai"
    }
}

impl ActorKindMark for Ai {
    fn icon(&self) -> IconName {
        IconName::new("computer")
    }

    fn own_word(&self, locale: &Locale) -> String {
        Mf2Texts::new(TEXTS, locale).plain("actor-kind-core-ai")
    }
}

/// A kind no object is registered for: it is still marked (a mark must be seen), by its key and the plain symbol.
pub(super) struct Unnamed<'a>(pub(super) &'a KindKey);

impl Keyed for Unnamed<'_> {
    fn key(&self) -> &str {
        self.0.as_str()
    }
}

impl ActorKindMark for Unnamed<'_> {
    fn icon(&self) -> IconName {
        IconName::new("dialog-information")
    }

    fn own_word(&self, _locale: &Locale) -> String {
        self.0.as_str().to_owned()
    }
}

/// Null Object of a value that is no [`KindKey`] (`AI`, `ai`, `core.AI`): the host is wrong, the record is still marked, with a fixed
/// word and never with the text that arrived.
pub(super) struct Unreadable;

impl Keyed for Unreadable {
    fn key(&self) -> &'static str {
        ""
    }
}

impl ActorKindMark for Unreadable {
    fn icon(&self) -> IconName {
        IconName::new("dialog-information")
    }

    fn own_word(&self, locale: &Locale) -> String {
        Mf2Texts::new(TEXTS, locale).plain("actor-kind-unknown")
    }
}

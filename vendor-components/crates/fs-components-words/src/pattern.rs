//! [`Pattern`]: the sentence template of ONE language, which fills itself.
//!
//! Pattern: Strategy — the formatter behind a pattern is a [`Words`]: this crate's template language, or the catalog of
//! that language (`MessageFormat` 2, ADR 0057). The text object only chooses the language; whoever wins fills itself.

use std::fmt;
use std::sync::Arc;

use crate::template::{Part, parse, render};
use crate::{Args, EnglishPlural, PluralRules, Said, TextId, Words};

/// Pattern: Value Object – a template refused: blank, malformed or nested too deeply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatternError;

impl fmt::Display for PatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not a sentence template")
    }
}

impl std::error::Error for PatternError {}

/// Pattern: Value Object – one language's template as written, with what fills it.
#[derive(Clone)]
pub struct Pattern {
    written: Arc<str>,
    words: Arc<dyn Words>,
}

impl Pattern {
    /// A template in this crate's language (`{name}`, `{n, plural, …}`) with the English plural rule (also German).
    ///
    /// # Errors
    /// [`PatternError`] for a blank or malformed template.
    pub fn parse(written: &str) -> Result<Self, PatternError> {
        Self::parse_with(written, EnglishPlural)
    }

    /// As [`Pattern::parse`], with the plural rule of its language.
    ///
    /// # Errors
    /// [`PatternError`] for a blank or malformed template.
    pub fn parse_with(
        written: &str,
        rules: impl PluralRules + 'static,
    ) -> Result<Self, PatternError> {
        let parts = parse(written).ok_or(PatternError)?;
        Ok(Self {
            written: written.into(),
            words: Arc::new(Template {
                parts,
                rules: Box::new(rules),
            }),
        })
    }

    /// A pattern that the catalog of its language fills (a packed `MessageFormat` 2 catalog): `words` is asked for `id`.
    /// `written` is the source as the translator wrote it; it is not parsed here.
    pub fn catalogued(written: &str, id: TextId, words: Arc<dyn Words>) -> Self {
        Self {
            written: written.into(),
            words: Arc::new(Under { id, words }),
        }
    }

    /// The source, for the outer edge only (export, translators).
    pub fn as_str(&self) -> &str {
        &self.written
    }

    /// The sentence with these values; `id` names it when it cannot be made.
    pub fn fill(&self, id: &TextId, args: &Args) -> Said {
        self.words.say(id, args)
    }
}

impl fmt::Debug for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Pattern({:?})", self.written)
    }
}

/// One parsed template of this crate's language.
struct Template {
    parts: Vec<Part>,
    rules: Box<dyn PluralRules>,
}

impl Words for Template {
    fn say(&self, id: &TextId, args: &Args) -> Said {
        let mut out = String::new();
        match render(&self.parts, args, self.rules.as_ref(), None, &mut out) {
            Some(()) => Said::found(id, out),
            None => Said::missing(id),
        }
    }
}

/// A catalog asked under the identifier it knows the message by, whatever the caller calls the text (an override has
/// another name than the shared message whose pattern won).
struct Under {
    id: TextId,
    words: Arc<dyn Words>,
}

impl Words for Under {
    fn say(&self, _: &TextId, args: &Args) -> Said {
        self.words.say(&self.id, args)
    }
}

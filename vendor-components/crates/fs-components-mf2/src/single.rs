//! One single `MessageFormat` 2 message as `Words`: what a language map of a text object holds (feature `compile`).
//!
//! Pattern: Adapter — `Mf2Texts` of one language with one message, and `Mf2Patterns` as the maker the text reader of
//! `fs-components-words` asks, so a `Pattern` of an AS2 map is filled by `mf2`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use fs_components_words::{Pattern, PatternError, Patterns, TextId};
use fs_types::{BasicValue, Language};

use crate::Mf2Texts;
use crate::backend::Compiled;
use crate::date_data::registry_for;
use crate::texts;

impl Mf2Texts {
    /// The texts of ONE message `written` in `language`, known as `id`. Dates are neutral, as with all sources.
    ///
    /// # Errors
    /// [`PatternError`] for a blank text or one that is no `MessageFormat` 2 message.
    pub fn message(language: &Language, id: &TextId, written: &str) -> Result<Self, PatternError> {
        let tag = language.canonical();
        if written.trim().is_empty() {
            return Err(PatternError);
        }
        let compiled = mf2::compile_str(written, &tag).map_err(|_| PatternError)?;
        let key = id.as_str().to_owned();
        Ok(Self {
            chain: vec![texts::Language {
                tag: tag.clone(),
                messages: Box::new(Compiled {
                    tag,
                    messages: HashMap::from([(key.clone(), written.to_owned())]),
                    cache: Mutex::new(HashMap::from([(key, Some(compiled))])),
                }),
                registry: registry_for(false),
            }],
        })
    }
}

/// Pattern: Strategy – the patterns of a text file are `MessageFormat` 2 messages.
#[derive(Debug, Clone, Copy, Default)]
pub struct Mf2Patterns;

impl Patterns for Mf2Patterns {
    fn pattern(
        &self,
        language: &Language,
        id: &TextId,
        written: &str,
    ) -> Result<Pattern, PatternError> {
        let words = Mf2Texts::message(language, id, written)?;
        Ok(Pattern::catalogued(written, id.clone(), Arc::new(words)))
    }
}

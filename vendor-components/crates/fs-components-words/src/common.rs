//! The shared words (`common.cancel`, `common.name` ...): data in `texts/common.as2.json`, read into [`CommonTexts`].
//!
//! Pattern: Builder over data, with a Strategy ([`Patterns`]) for what fills the sentences: the file is a collection of
//! text objects (AS2: `id` is the name, `summary` the meaning, `contentMap` the languages). A new word or language is a
//! line in the file, never code.

use std::collections::BTreeMap;
use std::fmt;

use fs_types::{BasicValue, Language, Line, ObjectName, Text, TextObject, Translated};
use serde::Deserialize;

use crate::{CommonTexts, Message, Pattern, PatternError, TextId};

/// The file of the shared words, as it is shipped.
const COMMON: &str = include_str!("../texts/common.as2.json");
/// The kind of an entry.
const TEXT: &str = "fs:Text";
/// The language the meanings are written in.
const MEANINGS_IN: &str = "en";

/// Pattern: Strategy – makes the [`Pattern`] of one language from what the file holds.
pub trait Patterns {
    /// The pattern of `written` in `language`; `id` is the name of the text.
    ///
    /// # Errors
    /// [`PatternError`] when `written` is no sentence of the language this maker reads.
    fn pattern(
        &self,
        language: &Language,
        id: &TextId,
        written: &str,
    ) -> Result<Pattern, PatternError>;
}

/// Pattern: Strategy – this crate's template language. Its plural rule is the English (and German) one; a text with
/// `MessageFormat` 2 values needs the maker of `fs-components-mf2`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Templates;

impl Patterns for Templates {
    fn pattern(&self, _: &Language, _: &TextId, written: &str) -> Result<Pattern, PatternError> {
        Pattern::parse(written)
    }
}

/// Pattern: Value Object – a text file refused, and which entry and rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextsError(String);

impl TextsError {
    fn at(entry: &str, problem: impl fmt::Display) -> Self {
        Self(format!("{entry}: {problem}"))
    }
}

impl fmt::Display for TextsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for TextsError {}

#[derive(Deserialize)]
struct Collection {
    items: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    #[serde(rename = "type")]
    kind: String,
    id: String,
    summary: String,
    content_map: BTreeMap<String, String>,
}

impl Entry {
    fn message(self, patterns: &dyn Patterns) -> Result<Message, TextsError> {
        let id = self.id.as_str();
        let refused = |problem: &dyn fmt::Display| TextsError::at(id, problem);
        if self.kind != TEXT {
            return Err(refused(&"not a text object"));
        }
        let name = ObjectName::parse(id).map_err(|e| refused(&e))?;
        let text_id = TextId::new(name.as_str());
        let mut values = Translated::default();
        for (tag, written) in &self.content_map {
            let language = Language::parse(tag).map_err(|_| refused(&"not a language tag"))?;
            let pattern = patterns
                .pattern(&language, &text_id, written)
                .map_err(|e| refused(&e))?;
            values.set(Some(language), pattern);
        }
        if values.is_empty() {
            return Err(refused(&"no language"));
        }
        let mut meaning = Line::default();
        meaning.set(
            Some(Language::parse(MEANINGS_IN).map_err(|_| refused(&"not a language tag"))?),
            Text::parse(&self.summary).map_err(|_| refused(&"no meaning"))?,
        );
        Ok(Message::new(TextObject::new(name, values), meaning))
    }
}

/// The text objects of a file in the shape of `texts/common.as2.json`, filled by `patterns`.
///
/// # Errors
/// [`TextsError`]: not such a file, an entry that breaks a rule, or a name given twice.
pub fn read_texts(file: &str, patterns: &dyn Patterns) -> Result<CommonTexts, TextsError> {
    let mut texts = CommonTexts::default();
    add_texts(&mut texts, file, patterns)?;
    Ok(texts)
}

/// Adds the text objects of such a file to `texts`: the one shared set holds the shared words and what packages bring.
///
/// # Errors
/// As [`read_texts`]; the entries before the refused one are in `texts` already.
pub fn add_texts(
    texts: &mut CommonTexts,
    file: &str,
    patterns: &dyn Patterns,
) -> Result<(), TextsError> {
    let collection: Collection =
        serde_json::from_str(file).map_err(|e| TextsError::at("file", e))?;
    for entry in collection.items {
        let message = entry.message(patterns)?;
        texts
            .add(message)
            .map_err(|taken| TextsError::at(taken.0.as_str(), "given twice"))?;
    }
    Ok(())
}

/// The shared words of FreeSynergy. A host puts them into its surroundings once:
/// `CommonSets::default().with(common_texts()?)`; everyone else holds a [`Common`](crate::Common) of the name.
///
/// # Errors
/// [`TextsError`] when the shipped file is broken (the tests of this crate read it).
pub fn common_texts() -> Result<CommonTexts, TextsError> {
    read_texts(COMMON, &Templates)
}

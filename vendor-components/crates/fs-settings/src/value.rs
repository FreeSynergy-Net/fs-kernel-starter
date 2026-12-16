//! The old shape of what a setting may hold ([`Kind`], [`Value`]) and the primitive form a store keeps ([`Raw`]).
//!
//! Pattern: Facade – the checking is in the value kind of the declaration ([`crate::DeclaredKind`]); these stay until
//! their callers are gone, with `From` both ways.

use fs_types::coded::Coded;
use fs_types::value_kind::Written;
use fs_types::{BasicValue, Flag, Integer, Language, TimeZoneName};

use crate::codes::SettingCode;
use crate::declared_kind::DeclaredKind;
use crate::layer::Layer;
use crate::names::SettingKey;

/// The kind of a setting, with its limits.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Yes or no.
    Flag,
    /// A whole number in `min..=max`.
    Whole {
        /// The smallest allowed.
        min: i64,
        /// The largest allowed.
        max: i64,
    },
    /// One key of a list (style ids, `light`/`dark`). The list belongs to the declaring block.
    Choice {
        /// The allowed keys, each a word.
        keys: Vec<String>,
    },
    /// A BCP 47 language tag (RFC 5646), normalised by fs-types `Language`.
    Language,
    /// An IANA time zone name (`Europe/Berlin`), checked by fs-types `TimeZoneName` against the tz database.
    Zone,
    /// One line of text of at most `max_chars` characters. Never a secret (lib rules).
    Text {
        /// The most characters allowed.
        max_chars: u32,
    },
}

/// A checked value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// Yes or no.
    Flag(bool),
    /// A whole number.
    Whole(i64),
    /// A key of the list.
    Choice(String),
    /// A language.
    Language(Language),
    /// A time zone.
    Zone(TimeZoneName),
    /// A text.
    Text(String),
}

/// The primitive form a store keeps (ADR 0086: primitive types, no JSON, no blob). TOML: boolean, integer, string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Raw {
    /// A boolean.
    Bool(bool),
    /// An integer.
    Int(i64),
    /// A string.
    Str(String),
}

impl Value {
    /// The primitive form.
    #[must_use]
    pub fn to_raw(&self) -> Raw {
        match self {
            Self::Flag(b) => Raw::Bool(*b),
            Self::Whole(n) => Raw::Int(*n),
            Self::Choice(s) | Self::Text(s) => Raw::Str(s.clone()),
            Self::Language(l) => Raw::Str(l.canonical()),
            Self::Zone(z) => Raw::Str(z.canonical()),
        }
    }
}

impl Kind {
    /// Reads `raw` as a value of this kind. `layer` only names where it came from in a failure.
    ///
    /// # Errors
    /// As [`DeclaredKind::read`].
    pub fn read(
        &self,
        key: &SettingKey,
        layer: Layer,
        raw: &Raw,
    ) -> Result<Value, Coded<SettingCode>> {
        DeclaredKind::from(self.clone()).read(key, layer, raw)
    }

    /// Whether `value` fits this kind (the same rules as [`Kind::read`] of its raw form).
    #[must_use]
    pub fn fits(&self, _key: &SettingKey, value: &Value) -> bool {
        DeclaredKind::from(self.clone()).fits(value)
    }
}

/// The written form of a value: what a value kind checks.
impl From<&Value> for Written {
    fn from(value: &Value) -> Self {
        match value.to_raw() {
            Raw::Bool(b) => Written::new(&b.to_string()),
            Raw::Int(n) => Written::new(&n.to_string()),
            Raw::Str(s) => Written::new(&s),
        }
    }
}

impl From<Flag> for Value {
    fn from(flag: Flag) -> Self {
        Self::Flag(flag.get())
    }
}

impl From<Integer> for Value {
    fn from(number: Integer) -> Self {
        Self::Whole(number.get())
    }
}

impl From<Language> for Value {
    fn from(language: Language) -> Self {
        Self::Language(language)
    }
}

impl From<TimeZoneName> for Value {
    fn from(zone: TimeZoneName) -> Self {
        Self::Zone(zone)
    }
}

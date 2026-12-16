//! The kinds a setting can have, one object each: what they are a kind of and how they narrow it.
//!
//! Pattern: Strategy – every kind is one [`SettingKind`] object over a basic type of fs-types; none has a case for another.

use fs_types::value_kind::{ValueKind, Written};
use fs_types::{BasicType, BasicValue, Language, TimeZoneName, TypeProblem};

use crate::codes::SettingCode;
use crate::declared_kind::leaf;
use crate::value::{Kind, Raw, Value};

/// Why a stored primitive is no value of a kind: the settings code and the problem of the value kind.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Misfit {
    pub(crate) code: SettingCode,
    pub(crate) problem: TypeProblem,
}

impl Misfit {
    fn new(code: SettingCode, problem: TypeProblem) -> Self {
        Self { code, problem }
    }

    /// The primitive is of another type. Only a stored value can be that, never a written one.
    fn wrong_type() -> Self {
        Self::new(SettingCode::WrongType, TypeProblem::Character)
    }
}

/// Pattern: Strategy – what one kind of setting adds to its basic type.
pub(crate) trait SettingKind: std::fmt::Debug + Send + Sync {
    /// The basic type it is a kind of (its name and standard).
    fn basic(&self) -> BasicType;

    /// The basic type whose rules give the canonical text of a written value.
    fn canonical_by(&self) -> BasicType {
        self.basic()
    }

    /// The primitive a text stands for; `None`: it is no such primitive.
    fn primitive(&self, text: &str) -> Option<Raw> {
        Some(Raw::Str(text.to_owned()))
    }

    /// The value of a stored primitive, within the limits of this kind.
    fn narrow(&self, raw: &Raw) -> Result<Value, Misfit>;

    /// The words one of which the value must be; `None` for a kind that is no list.
    fn choices(&self) -> Option<&[String]> {
        None
    }

    /// What a new write of `typed` stores: the leaf tidies it (`yes` is `true`, `DE-at` is `de-AT`), `narrow` decides.
    fn settle(&self, typed: &str) -> Result<Raw, Misfit> {
        let tidy = leaf(self.canonical_by())
            .check(&Written::new(typed))
            .map_err(|problem| Misfit::new(SettingCode::WrongType, problem))?;
        let raw = self
            .primitive(tidy.as_str())
            .ok_or_else(Misfit::wrong_type)?;
        self.narrow(&raw).map(|value| value.to_raw())
    }

    /// The old shape (facade until the callers of [`Kind`] are gone).
    fn facade(&self) -> Kind;
}

/// Yes or no.
#[derive(Debug)]
pub(crate) struct FlagKind;

impl SettingKind for FlagKind {
    fn basic(&self) -> BasicType {
        BasicType::Flag
    }

    fn primitive(&self, text: &str) -> Option<Raw> {
        text.parse().ok().map(Raw::Bool)
    }

    fn narrow(&self, raw: &Raw) -> Result<Value, Misfit> {
        match raw {
            Raw::Bool(b) => Ok(Value::Flag(*b)),
            _ => Err(Misfit::wrong_type()),
        }
    }

    fn facade(&self) -> Kind {
        Kind::Flag
    }
}

/// A whole number in `min..=max`.
#[derive(Debug)]
pub(crate) struct RangedKind {
    pub(crate) min: i64,
    pub(crate) max: i64,
}

impl SettingKind for RangedKind {
    fn basic(&self) -> BasicType {
        BasicType::Integer
    }

    fn primitive(&self, text: &str) -> Option<Raw> {
        text.parse().ok().map(Raw::Int)
    }

    fn narrow(&self, raw: &Raw) -> Result<Value, Misfit> {
        match raw {
            Raw::Int(n) if (self.min..=self.max).contains(n) => Ok(Value::Whole(*n)),
            Raw::Int(_) => Err(Misfit::new(
                SettingCode::OutOfRange,
                TypeProblem::OutOfRange,
            )),
            _ => Err(Misfit::wrong_type()),
        }
    }

    fn facade(&self) -> Kind {
        Kind::Whole {
            min: self.min,
            max: self.max,
        }
    }
}

/// One key of a list.
#[derive(Debug)]
pub(crate) struct ListedKind {
    pub(crate) keys: Vec<String>,
}

impl SettingKind for ListedKind {
    fn basic(&self) -> BasicType {
        BasicType::Choice
    }

    // the leaf `choice` of fs-types has no list of its own and a `Part` takes lower-case keys only: the list is ours
    fn canonical_by(&self) -> BasicType {
        BasicType::Text
    }

    // a key is compared exactly as written: nothing is trimmed or normalised
    fn settle(&self, typed: &str) -> Result<Raw, Misfit> {
        self.narrow(&Raw::Str(typed.to_owned()))
            .map(|value| value.to_raw())
    }

    fn narrow(&self, raw: &Raw) -> Result<Value, Misfit> {
        match raw {
            Raw::Str(s) if self.keys.contains(s) => Ok(Value::Choice(s.clone())),
            Raw::Str(_) => Err(Misfit::new(
                SettingCode::UnknownChoice,
                TypeProblem::NotInList,
            )),
            _ => Err(Misfit::wrong_type()),
        }
    }

    fn choices(&self) -> Option<&[String]> {
        Some(&self.keys)
    }

    fn facade(&self) -> Kind {
        Kind::Choice {
            keys: self.keys.clone(),
        }
    }
}

/// A BCP 47 language tag.
#[derive(Debug)]
pub(crate) struct LanguageKind;

impl SettingKind for LanguageKind {
    fn basic(&self) -> BasicType {
        BasicType::Language
    }

    fn narrow(&self, raw: &Raw) -> Result<Value, Misfit> {
        match raw {
            Raw::Str(s) => Language::parse(s)
                .map(Value::Language)
                .map_err(|p| Misfit::new(SettingCode::BadLanguage, p)),
            _ => Err(Misfit::wrong_type()),
        }
    }

    fn facade(&self) -> Kind {
        Kind::Language
    }
}

/// An IANA time zone name.
#[derive(Debug)]
pub(crate) struct ZoneKind;

impl SettingKind for ZoneKind {
    fn basic(&self) -> BasicType {
        BasicType::TimeZone
    }

    fn narrow(&self, raw: &Raw) -> Result<Value, Misfit> {
        match raw {
            Raw::Str(s) => TimeZoneName::parse(s)
                .map(Value::Zone)
                .map_err(|p| Misfit::new(SettingCode::BadZone, p)),
            _ => Err(Misfit::wrong_type()),
        }
    }

    fn facade(&self) -> Kind {
        Kind::Zone
    }
}

/// One line of text of at most `max_chars` characters.
#[derive(Debug)]
pub(crate) struct LineKind {
    pub(crate) max_chars: u32,
}

impl SettingKind for LineKind {
    fn basic(&self) -> BasicType {
        BasicType::Text
    }

    // never stricter than the read on emptiness or length; control characters are refused on new writes
    fn settle(&self, typed: &str) -> Result<Raw, Misfit> {
        let tidy = leaf(BasicType::Text).check(&Written::new(typed));
        let line = match &tidy {
            Ok(canonical) => canonical.as_str(),
            // empty or blank stays as written
            Err(TypeProblem::Empty) if !typed.chars().any(char::is_control) => typed,
            // the leaf has a cap of its own; the declared limit decides
            Err(TypeProblem::TooLong) => typed.trim(),
            Err(problem) => return Err(Misfit::new(SettingCode::WrongType, *problem)),
        };
        self.narrow(&Raw::Str(line.to_owned()))
            .map(|value| value.to_raw())
    }

    fn narrow(&self, raw: &Raw) -> Result<Value, Misfit> {
        let Raw::Str(s) = raw else {
            return Err(Misfit::wrong_type());
        };
        let fits = u32::try_from(s.chars().count()).is_ok_and(|n| n <= self.max_chars);
        if fits && !s.contains(['\n', '\r']) {
            Ok(Value::Text(s.clone()))
        } else {
            Err(Misfit::new(SettingCode::TextTooLong, TypeProblem::TooLong))
        }
    }

    fn facade(&self) -> Kind {
        Kind::Text {
            max_chars: self.max_chars,
        }
    }
}

//! The `schema` of an entry of `catalog/settings.toml`, read into a value kind and its default.
//!
//! Pattern: Adapter – a subset of JSON Schema 2020-12 onto the value kinds of [`DeclaredKind`]; any other shape is refused.

use fs_types::{BasicValue, Language};
use serde::Deserialize;
use toml::Value as Toml;

use crate::declared_kind::DeclaredKind;
use crate::setting_kinds::{FlagKind, LanguageKind, LineKind, ListedKind, RangedKind};
use crate::value::Value;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SchemaRaw {
    #[serde(rename = "type")]
    ty: String,
    #[serde(rename = "enum")]
    pub(crate) choices: Option<Vec<String>>,
    format: Option<String>,
    minimum: Option<i64>,
    maximum: Option<i64>,
    #[serde(rename = "maxLength")]
    max_length: Option<u32>,
    default: Toml,
}

/// Which part of an entry is wrong.
pub(crate) enum SchemaProblem {
    Schema,
    Default,
}

/// The closed mapping of a `schema` onto a value kind and its default; any other shape is `Schema`.
pub(crate) fn read_schema(
    s: &SchemaRaw,
    from_source: bool,
) -> Result<(DeclaredKind, Value), SchemaProblem> {
    use SchemaProblem::{Default as BadDefault, Schema};
    let only = |enum_: bool, format: bool, range: bool, len: bool| {
        (s.choices.is_some(), s.format.is_some()) == (enum_, format)
            && (s.minimum.is_some() || s.maximum.is_some()) == range
            && s.max_length.is_some() == len
    };
    let (kind, default) = match s.ty.as_str() {
        "boolean" if !from_source && only(false, false, false, false) => (
            DeclaredKind::of(FlagKind),
            s.default.as_bool().map(Value::Flag),
        ),
        "integer" if !from_source && only(false, false, true, false) => {
            let (Some(min), Some(max)) = (s.minimum, s.maximum) else {
                return Err(Schema);
            };
            (
                DeclaredKind::of(RangedKind { min, max }),
                s.default.as_integer().map(Value::Whole),
            )
        }
        "string" if only(true, false, false, false) => {
            let list = s.choices.clone().ok_or(Schema)?;
            let d = s.default.as_str().map(|t| Value::Choice(t.to_owned()));
            (DeclaredKind::of(ListedKind { keys: list }), d)
        }
        // `enum-from`: the list is not in the file; until `fill` it is the default alone
        "string" if from_source && only(false, false, false, false) => {
            let d = s.default.as_str().map(|t| Value::Choice(t.to_owned()));
            let first = s.default.as_str().map(|t| vec![t.to_owned()]);
            let keys = first.unwrap_or_default();
            (DeclaredKind::of(ListedKind { keys }), d)
        }
        "string"
            if !from_source
                && only(false, true, false, false)
                && s.format.as_deref() == Some("bcp47") =>
        {
            let d = s.default.as_str().and_then(|t| Language::parse(t).ok());
            (DeclaredKind::of(LanguageKind), d.map(Value::Language))
        }
        "string" if !from_source && only(false, false, false, true) => {
            let max_chars = s.max_length.ok_or(Schema)?;
            let d = s.default.as_str().map(|t| Value::Text(t.to_owned()));
            (DeclaredKind::of(LineKind { max_chars }), d)
        }
        _ => return Err(Schema),
    };
    default.map(|d| (kind, d)).ok_or(BadDefault)
}

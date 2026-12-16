//! The value kind of a declared setting: a [`ValueKind`] of fs-types with the limits of the declaration.
//!
//! Pattern: Decorator – the leaf of the basic type checks first (the only source of a [`Canonical`]), the
//! [`SettingKind`] narrows. The old [`Kind`] is a facade over it, both ways.

use std::sync::Arc;

use fs_types::BasicType;
use fs_types::TypeProblem;
use fs_types::coded::Coded;
use fs_types::value_kind::{
    BasicKind, Canonical, Part, StandardName, ValueKind, ValueKindName, Written,
};

use crate::codes::{SettingCode, keys};
use crate::layer::Layer;
use crate::names::SettingKey;
use crate::setting_kinds::{
    FlagKind, LanguageKind, LineKind, ListedKind, Misfit, RangedKind, SettingKind, ZoneKind,
};
use crate::value::{Kind, Raw, Value};

/// Pattern: Value Object – the value kind of one setting. Equal when the kind and its limits are equal.
#[derive(Clone, Debug)]
pub struct DeclaredKind(Arc<dyn SettingKind>);

/// The leaf of a basic type of [`crate::setting_kinds`].
pub(crate) fn leaf(basic: BasicType) -> &'static BasicKind {
    BasicKind::of(basic).expect("fs-types has a leaf for every basic type but `unknown`")
}

impl DeclaredKind {
    pub(crate) fn of(kind: impl SettingKind + 'static) -> Self {
        Self(Arc::new(kind))
    }

    /// Reads the stored `raw` as a value of this kind. `layer` only names where it came from in a failure.
    ///
    /// # Errors
    /// `wrong-type`, `out-of-range`, `unknown-choice`, `bad-language`, `bad-zone`, `text-too-long` with `key` and `layer`.
    pub fn read(
        &self,
        key: &SettingKey,
        layer: Layer,
        raw: &Raw,
    ) -> Result<Value, Coded<SettingCode>> {
        self.0.narrow(raw).map_err(|misfit| {
            Coded::new(misfit.code)
                .with_text(keys::KEY, key.as_str())
                .with_text(keys::LAYER, layer.as_str())
        })
    }

    /// The words one of which the value must be, in the order declared; `None` when this kind is no list.
    #[must_use]
    pub fn choices(&self) -> Option<&[String]> {
        self.0.choices()
    }

    /// Whether `value` fits (the same rules as [`Self::read`] of its raw form).
    #[must_use]
    pub fn fits(&self, value: &Value) -> bool {
        self.0.narrow(&value.to_raw()).is_ok_and(|v| &v == value)
    }

    /// What a NEW write of `written` stores: tidied by the rules of the basic type, then read back by the same rule
    /// [`Self::read`] uses, so nothing is written that would not be read.
    pub(crate) fn settle(&self, written: &Written) -> Result<Raw, Misfit> {
        self.0.settle(written.as_str())
    }

    /// The primitive form of `text` (a profile record holds text). Whether it fits the limits says [`Self::read`].
    pub(crate) fn raw_of_text(&self, text: &str) -> Option<Raw> {
        self.0.primitive(text)
    }
}

impl ValueKind for DeclaredKind {
    fn name(&self) -> &ValueKindName {
        leaf(self.0.basic()).name()
    }

    fn standard(&self) -> &StandardName {
        leaf(self.0.basic()).standard()
    }

    fn parts(&self) -> &[Part] {
        &[]
    }

    /// The same answer as a write ([`DeclaredKind::settle`]). One limit of fs-types: it has no canonical form for the
    /// empty line, so that one value, which a write accepts, answers `Empty` here.
    fn check(&self, written: &Written) -> Result<Canonical, TypeProblem> {
        let raw = self.settle(written).map_err(|misfit| misfit.problem)?;
        leaf(self.0.canonical_by()).check(&raw.written())
    }
}

impl PartialEq for DeclaredKind {
    fn eq(&self, other: &Self) -> bool {
        self.0.facade() == other.0.facade()
    }
}

impl Eq for DeclaredKind {}

impl PartialEq<Kind> for DeclaredKind {
    fn eq(&self, other: &Kind) -> bool {
        self.0.facade() == *other
    }
}

/// The one place the closed old list is turned into its objects.
impl From<Kind> for DeclaredKind {
    fn from(old: Kind) -> Self {
        match old {
            Kind::Flag => Self::of(FlagKind),
            Kind::Whole { min, max } => Self::of(RangedKind { min, max }),
            Kind::Choice { keys } => Self::of(ListedKind { keys }),
            Kind::Language => Self::of(LanguageKind),
            Kind::Zone => Self::of(ZoneKind),
            Kind::Text { max_chars } => Self::of(LineKind { max_chars }),
        }
    }
}

impl From<&DeclaredKind> for Kind {
    fn from(kind: &DeclaredKind) -> Self {
        kind.0.facade()
    }
}

//! `fs-components-words`: text a person reads is translatable (ADR 0057, coding rules §2a).
//!
//! A program asks a [`Words`] for a sentence: a [`TextId`] plus named values ([`Args`], each with
//! its kind). The template of the language decides word order, plural form and formatting. No UI
//! framework (std, the basic types of `fs-types` and JSON for the shared words), so apps and components can both use it.
//!
//! A text a person reads is one object with all its languages inside: [`Readable`] over the base
//! `fs_types::Variants` ([`Message`], [`Sentence`], [`CommonTexts`], [`Common`], [`Extends`]).
//!
//! Pattern: Strategy (`Words`, `PluralRules`) + Strategy (`DateNames`, names of calendar fields) + Strategy (`Readable`) + Newtype (`TextId`) —
//! see `DESIGN.md` for why. This file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

mod args;
mod catalog;
mod common;
mod date_names;
mod english;
mod fallback;
mod format;
mod locale;
mod localized;
mod message;
mod pattern;
mod plural_rules;
mod readable;
mod resolve;
mod said;
mod setting;
mod template;
mod text_id;
mod week_start;
mod words;

pub use args::{Args, Value};
pub use catalog::{Catalog, CatalogError};
pub use common::{Patterns, Templates, TextsError, add_texts, common_texts, read_texts};
pub use date_names::{DateNames, Weekday, Width};
pub use english::English;
#[allow(deprecated)] // the old item stays until its last caller is gone
pub use fallback::Fallback;
pub use locale::{Locale, LocaleError};
pub use localized::Localized;
pub use message::{Common, CommonTexts, Extends, Message, Sentence};
pub use pattern::{Pattern, PatternError};
pub use plural_rules::{EnglishPlural, PluralCategory, PluralRules, PolishPlural};
pub use readable::Readable;
pub use resolve::{Chosen, Env, LanguageSource, ProcessEnv, Resolved, load_and_resolve, resolve};
pub use said::Said;
pub use setting::LanguageSetting;
pub use text_id::TextId;
pub use week_start::{WEEK_START_CHOICES, with_week_start};
pub use words::Words;

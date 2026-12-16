//! The font of a window: `fs.look.font` names a [`FontChoice`], an OVERLAY on the style's own fonts. The style is never copied; the
//! style-to-tokens adapter applies the choice at its seam ([`StyleTheme::with_font`]).
//!
//! Pattern: Decorator (the choice wraps the tokens of a style and changes only the sans family) + Strategy ([`InstalledFonts`], who
//! knows which families can be loaded: the system's font database, a list in a test). Deviation from the cut: the decorator takes the
//! theme of the style (`StyleTheme::with_font(self, &FontChoice)`), not the style, so the style stays untouched and the scale
//! decorates the same theme. [`FontChoice::Own`] is "the style's own fonts": the theme as it was, pictures unchanged.

use std::collections::BTreeMap;
use std::sync::{OnceLock, PoisonError, RwLock};

use blinc_theme::FontFamily;
use fontdb::{Database, Family, Query};

use crate::StyleTheme;

/// The font a window draws its text in.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum FontChoice {
    /// The style's own fonts (the default).
    #[default]
    Own,
    /// A family by name, with the families that follow it.
    Named {
        /// The family, asked of the installed fonts by name.
        family: String,
        /// The families tried when the first one lacks a glyph.
        fallbacks: Vec<String>,
    },
}

impl FontChoice {
    /// The family name, `None` for the style's own fonts.
    pub fn family(&self) -> Option<&str> {
        match self {
            Self::Own => None,
            Self::Named { family, .. } => Some(family),
        }
    }
}

/// The fonts that can be loaded on this machine.
pub trait InstalledFonts: Send + Sync {
    /// Whether the family `name` can be loaded (a generic name such as `sans-serif` always can).
    fn has(&self, name: &str) -> bool;
}

/// The system's fonts (the font database Blinc reads them with), read once per process.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemFonts;

impl InstalledFonts for SystemFonts {
    fn has(&self, name: &str) -> bool {
        static DB: OnceLock<Database> = OnceLock::new();
        let db = DB.get_or_init(|| {
            let mut db = Database::new();
            db.load_system_fonts();
            db
        });
        let family = match name {
            "sans-serif" => Family::SansSerif,
            "serif" => Family::Serif,
            "monospace" => Family::Monospace,
            other => Family::Name(other),
        };
        db.query(&Query {
            families: &[family],
            ..Query::default()
        })
        .is_some()
    }
}

/// The choices of `fs.look.font`, shipped as data (`data/fonts.toml`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontRules {
    named: BTreeMap<String, FontChoice>,
}

/// The choice value that means "the style's own fonts".
pub const STYLE_OWN: &str = "style";

impl FontRules {
    /// The shipped rules.
    ///
    /// # Panics
    /// When the shipped file is not what it says it is (a test reads it).
    pub fn shipped() -> Self {
        let table: toml::Table = include_str!("../data/fonts.toml")
            .parse()
            .expect("data/fonts.toml is TOML");
        let fonts = table.get("font").and_then(toml::Value::as_table);
        let words = |v: &toml::Value| -> Vec<String> {
            v.as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(toml::Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default()
        };
        let named = fonts
            .expect("[font.*]")
            .iter()
            .map(|(name, entry)| {
                let family = entry.get("family").and_then(toml::Value::as_str);
                let choice = FontChoice::Named {
                    family: family.expect("family").to_owned(),
                    fallbacks: entry.get("fallbacks").map(words).unwrap_or_default(),
                };
                (name.clone(), choice)
            })
            .collect();
        Self { named }
    }

    /// The choice a settings value names; `None` when it is none of the declared words.
    pub fn choice(&self, word: &str) -> Option<FontChoice> {
        if word == STYLE_OWN {
            return Some(FontChoice::Own);
        }
        self.named.get(word).cloned()
    }

    /// Every declared word: the style's own first, then the families.
    pub fn words(&self) -> Vec<&str> {
        std::iter::once(STYLE_OWN)
            .chain(self.named.keys().map(String::as_str))
            .collect()
    }
}

impl StyleTheme {
    /// The same theme with the sans family of `choice` (Decorator: only the family changes; the style's own fonts return it as it was).
    #[must_use]
    pub fn with_font(mut self, choice: &FontChoice) -> Self {
        if let FontChoice::Named { family, fallbacks } = choice {
            let mut rest: Vec<&str> = fallbacks.iter().map(String::as_str).collect();
            rest.push("sans-serif");
            self.typography.font_sans = FontFamily::new(family, rest);
        }
        self
    }
}

static CURRENT: RwLock<FontChoice> = RwLock::new(FontChoice::Own);

/// The font the process draws with (the style bundles take it).
pub fn current_font() -> FontChoice {
    CURRENT
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Chooses the font of the process; the next bundle of a style is made with it.
pub fn use_font(choice: FontChoice) {
    *CURRENT.write().unwrap_or_else(PoisonError::into_inner) = choice;
}

//! A style that was chosen: a built-in one or an installed theme, as one value.
//!
//! Pattern: Value Object with Flyweight – a theme read from the registry is kept once per name for the life of the process, so
//! every view holds the same `&'static Style`, exactly like a built-in one. A new look is a new theme folder, no code.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Mutex, PoisonError};

use crate::style::{Style, StyleId, style};
use crate::theme_note::StackNote;
use crate::theme_registry::{ThemeKind, ThemeRef, ThemeRegistry};
use crate::theme_stack::{ThemeStack, read_stack};

/// The name of a style: of a built-in one or of an installed theme (`paper`, `soft@user`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StyleName(String);

impl StyleName {
    /// The name in `text`, if it can be a name at all (no path, no list, no blank).
    pub fn parse(text: &str) -> Option<Self> {
        ThemeStack::is_valid_name(&ThemeRef::parse(text).name).then(|| Self(text.to_owned()))
    }

    /// The name as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Every name that can be chosen: the built-in ones first, then the installed themes of `registry`.
    pub fn all(registry: &dyn ThemeRegistry) -> Vec<StyleName> {
        let mut all: Vec<StyleName> = StyleId::ALL
            .iter()
            .map(|id| Self(id.name().to_owned()))
            .collect();
        for name in registry.names(ThemeKind::Style) {
            let name = Self(name);
            if !all.contains(&name) {
                all.push(name);
            }
        }
        all
    }
}

impl fmt::Display for StyleName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The style chosen; copied freely, equal only to itself.
#[derive(Debug, Clone, Copy)]
pub struct ChosenStyle(&'static Style);

impl PartialEq for ChosenStyle {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl Eq for ChosenStyle {}

impl From<StyleId> for ChosenStyle {
    fn from(id: StyleId) -> Self {
        Self(style(id))
    }
}

/// A chosen style with what the reader of its theme had to say (never silent).
#[derive(Debug, Clone)]
pub struct Found {
    /// The style, complete.
    pub style: ChosenStyle,
    /// What was not taken as the theme asked.
    pub notes: Vec<StackNote>,
}

impl ChosenStyle {
    /// The built-in style of this name, else the installed theme of this name; `None` when neither has it.
    pub fn find(registry: &dyn ThemeRegistry, name: &StyleName) -> Option<Found> {
        if let Some(id) = StyleId::from_name(name.as_str()) {
            return Some(Found {
                style: id.into(),
                notes: Vec::new(),
            });
        }
        let wanted = ThemeRef::parse(name.as_str());
        if !registry.names(ThemeKind::Style).contains(&wanted.name) {
            return None;
        }
        let read = read_stack(registry, &ThemeStack::new([name.as_str()]));
        Some(Found {
            style: Self(kept(name, read.style)),
            notes: read.notes,
        })
    }

    /// The style itself.
    pub fn style(self) -> &'static Style {
        self.0
    }

    /// Whether this is one of the built-in styles (not a theme of a file).
    pub fn is_builtin(self) -> bool {
        std::ptr::eq(self.0, style(self.0.id))
    }
}

/// The one kept copy of a theme: the same name with the same content is never kept twice.
fn kept(name: &StyleName, read: Style) -> &'static Style {
    static KEPT: Mutex<BTreeMap<StyleName, Vec<&'static Style>>> = Mutex::new(BTreeMap::new());
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let same = kept.entry(name.clone()).or_default();
    if let Some(s) = same.iter().find(|s| ***s == read) {
        return s;
    }
    let s: &'static Style = Box::leak(Box::new(read));
    same.push(s);
    s
}

#[cfg(test)]
mod tests {
    use super::{ChosenStyle, StyleName};
    use crate::style::StyleId;
    use crate::theme_registry::{MemoryRegistry, ThemeKind};

    #[test]
    fn a_built_in_name_is_the_built_in_and_an_unknown_name_is_nothing() {
        let none = MemoryRegistry::default();
        let apple = StyleName::parse("apple").expect("name");
        let found = ChosenStyle::find(&none, &apple).expect("built in");
        assert!(found.style.is_builtin() && found.notes.is_empty());
        assert_eq!(found.style, StyleId::Apple.into());
        let paper = StyleName::parse("paper").expect("name");
        assert!(ChosenStyle::find(&none, &paper).is_none());
        assert!(StyleName::parse("a,b").is_none() && StyleName::parse("../x").is_none());
    }

    #[test]
    fn a_theme_is_read_once_and_listed_after_the_built_ins() {
        let themes = MemoryRegistry::default().with(
            ThemeKind::Style,
            "paper",
            ":root { --background: #fbf7ee; }",
        );
        let paper = StyleName::parse("paper").expect("name");
        let first = ChosenStyle::find(&themes, &paper).expect("installed").style;
        assert!(!first.is_builtin());
        assert_eq!(
            ChosenStyle::find(&themes, &paper).expect("again").style,
            first
        );
        let all = StyleName::all(&themes);
        assert_eq!(all.len(), StyleId::ALL.len() + 1);
        assert_eq!(all.last(), Some(&paper));
    }
}

//! The registry of the host: the folders of this machine (system folder, user folder over it; `default_registry` of fs-components-styles)
//! plus the built-in style names the window host draws today (`StyleId::ALL`). The folders bring the CSS themes and the icon sets, the
//! built-in names are there even when no folder exists (the system folder belongs to the package `freesynergy-filesystem`).
//!
//! Pattern: Composite/Adapter (`ThemeRegistry` over a `ThemeRegistry`): the names of the inner registry plus the built-in names. The same registry is the
//! `ChoiceSource` of the settings (Strategy: [`ResourceChoices`], ONE adapter for the five kinds): the settings service and the host get one list.

use fs_components_styles::StyleId;
use fs_components_styles::theme_registry::{
    ThemeError, ThemeFile, ThemeKind, ThemeName, ThemeRegistry,
};
use fs_settings::ChoiceSource;

/// An inner registry with the built-in style names added.
#[derive(Clone, Debug)]
pub struct HostRegistry<R> {
    inner: R,
}

impl<R: ThemeRegistry> HostRegistry<R> {
    /// Over `inner` (the folders).
    #[must_use]
    pub fn over(inner: R) -> Self {
        Self { inner }
    }
}

impl<R: ThemeRegistry> ThemeRegistry for HostRegistry<R> {
    fn names(&self, kind: ThemeKind) -> Vec<ThemeName> {
        let mut all = self.inner.names(kind);
        if kind == ThemeKind::Style {
            all.extend(
                StyleId::ALL
                    .iter()
                    .filter_map(|s| ThemeName::parse(s.name()).ok()),
            );
        }
        all.sort();
        all.dedup();
        all
    }

    fn load(&self, kind: ThemeKind, name: &ThemeName) -> Result<ThemeFile, ThemeError> {
        match self.inner.load(kind, name) {
            Err(ThemeError::NotFound(_)) if self.names(kind).iter().any(|n| n == name) => Err(
                ThemeError::Unreadable(format!("{name}: built in, there is no CSS text of it")),
            ),
            other => other,
        }
    }
}

/// The registry of this machine.
#[must_use]
pub fn standard() -> HostRegistry<impl ThemeRegistry> {
    HostRegistry::over(fs_components_styles::default_registry())
}

/// The kind a source text names: `resource:<word>`, the word asked of the ONE owner of the kinds (`ThemeKind::from_word` of the styles crate), no copy of its table here.
fn kind_of(from: &str) -> Option<ThemeKind> {
    ThemeKind::from_word(from.strip_prefix("resource:")?)
}

/// Any registry as the source of the choices `resource:<kind>` (`enum-from` of `catalog/settings.toml`). An unknown kind is `None`
/// (an error of the file), a kind without names is an empty list (only the default).
///
/// Pattern: Strategy (adapter of a [`ThemeRegistry`] onto `ChoiceSource`).
pub struct ResourceChoices<'a>(pub &'a dyn ThemeRegistry);

impl ChoiceSource for ResourceChoices<'_> {
    fn choices(&self, from: &str) -> Option<Vec<String>> {
        let names = self.0.names(kind_of(from)?);
        Some(names.iter().map(|n| n.as_str().to_owned()).collect())
    }
}

impl<R: ThemeRegistry> ChoiceSource for HostRegistry<R> {
    fn choices(&self, from: &str) -> Option<Vec<String>> {
        ResourceChoices(self).choices(from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_is_found_by_its_word_and_nothing_else_is() {
        for kind in ThemeKind::ALL {
            assert_eq!(kind_of(&format!("resource:{}", kind.word())), Some(kind));
        }
        assert_eq!(kind_of("resource:theme"), Some(ThemeKind::Style));
        assert_eq!(kind_of("resource:nothing"), None);
        assert_eq!(kind_of("theme"), None);
    }
}

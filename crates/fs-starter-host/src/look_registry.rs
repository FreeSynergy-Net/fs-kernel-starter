//! The registry of the host: the folders of this machine (system folder, user folder over it; `default_registry` of fs-components-styles)
//! plus the built-in style names the window host draws today (`StyleId::ALL`). The folders bring the CSS themes and the icon sets, the
//! built-in names are there even when no folder exists (the system folder belongs to the package `freesynergy-filesystem`).
//!
//! Pattern: Composite/Adapter (`ThemeRegistry` over a `ThemeRegistry`): the names of the inner registry plus the built-in names. The same registry is the
//! `ChoiceSource` of the settings (Strategy: [`ResourceChoices`], ONE adapter for the five kinds): the settings service and the host get one list.

use fs_components_styles::StyleId;
use fs_components_styles::theme_registry::{ThemeError, ThemeFile, ThemeKind, ThemeRegistry};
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
    fn names(&self, kind: ThemeKind) -> Vec<String> {
        let mut all = self.inner.names(kind);
        if kind == ThemeKind::Style {
            all.extend(StyleId::ALL.iter().map(|s| s.name().to_owned()));
        }
        all.sort();
        all.dedup();
        all
    }

    fn load(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError> {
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

/// The kind a source text names: `resource:theme` is a style, `resource:icon-set`, `font`, `motion`, `sound` the others. One table, no case per setting.
fn kind_of(from: &str) -> Option<ThemeKind> {
    Some(match from.strip_prefix("resource:")? {
        "theme" => ThemeKind::Style,
        "icon-set" => ThemeKind::IconSet,
        "font" => ThemeKind::Font,
        "motion" => ThemeKind::Motion,
        "sound" => ThemeKind::Sound,
        _ => return None,
    })
}

/// Any registry as the source of the choices `resource:<kind>` (`enum-from` of `catalog/settings.toml`). An unknown kind is `None`
/// (an error of the file), a kind without names is an empty list (only the default).
///
/// Pattern: Strategy (adapter of a [`ThemeRegistry`] onto `ChoiceSource`).
pub struct ResourceChoices<'a>(pub &'a dyn ThemeRegistry);

impl ChoiceSource for ResourceChoices<'_> {
    fn choices(&self, from: &str) -> Option<Vec<String>> {
        Some(self.0.names(kind_of(from)?))
    }
}

impl<R: ThemeRegistry> ChoiceSource for HostRegistry<R> {
    fn choices(&self, from: &str) -> Option<Vec<String>> {
        ResourceChoices(self).choices(from)
    }
}

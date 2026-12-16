//! The keys and words of the look settings of the scaffold: `fs.look.theme` (the style, by name), `fs.look.icon-set`, `fs.look.motion`, `fs.look.sound` (by name). A theme is only CSS (no icon, no font), global and
//! complete, overridable per program (the layers of fs-settings: program over person over default).
//!
//! The DECLARATIONS are not here: they are data in `catalog/settings.toml` (`scaffold_catalog` in [`crate::settings`]); the lists of names are named there
//! by `enum-from = "resource:<kind>"` and come from the theme registry through a `ChoiceSource`. What stays here are the constants the host reads
//! the values with. Light or dark is NOT a key of the scaffold: it is `fs.look.scheme` of the shared catalog (`fs_settings::SCHEME`,
//! `light` or `dark`); nothing stored means: follow the system.
//!
//! Pattern: none of its own (constants); the Strategy is `ChoiceSource` of fs-settings.

/// `fs.look.theme`: the style (CSS) by name.
pub const THEME: (&str, &str) = ("look", "theme");
/// `fs.look.icon-set`: the icon set by name, or [`ICON_SET_OWN`].
pub const ICON_SET: (&str, &str) = ("look", "icon-set");

/// Nothing stored: follow the system (the portal's `color-scheme`). Never a stored value.
pub const SCHEME_SYSTEM: &str = "system";
/// Light.
pub const SCHEME_LIGHT: &str = "light";
/// Dark.
pub const SCHEME_DARK: &str = "dark";
/// The icon set of the style itself (the value when the person chose none).
pub const ICON_SET_OWN: &str = "style";
/// The style that holds when nothing else does (the last step of the order).
pub const THEME_FALLBACK: &str = "admin";
/// `fs.look.motion`: the animations by name (resource kind `Motion`; same).
pub const MOTION: (&str, &str) = ("look", "motion");
/// `fs.look.sound`: the sounds by name (resource kind `Sound`; same).
pub const SOUND: (&str, &str) = ("look", "sound");
/// The value of font, motion and sound when none is chosen: the default of the program.
pub const RESOURCE_DEFAULT: &str = "default";

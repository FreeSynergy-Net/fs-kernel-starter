//! The scale of a window: `fs.look.compact` (denser spacing) and `fs.look.zoom` (text and spacing, in percent) are two inputs of ONE
//! [`Scale`], which the style-to-tokens adapter applies at its seam (`StyleTheme::scaled`).
//!
//! Pattern: Decorator (the scale wraps the tokens of a style and changes only their sizes) + Observer ([`ScaleFollows`] is an
//! `fs_settings::OnChange`, the shape of `StyleFollows`). Deviation: the zoom is a [`Percent`] value object here, not an
//! `fs_types::Quantity` (its dimension registry is no weight for a render crate; the settings kind already holds the range).
//! 100 percent and compact off are the style's own sizes: pictures stay as they were. A value out of the bounds or of another kind
//! changes nothing. Layers (program over global, delete falls back) are those of `Settings`: the observer is told the effective value.

use std::sync::{Mutex, PoisonError, RwLock};

use blinc_core::BlincContextState;
use fs_components_styles::current_style;
use fs_settings::{COMPACT, Change, DeclaredKind, OnChange, Value, ZOOM};

use crate::StyleTheme;
use blinc_theme::SpacingTokens;

/// The full key (`fs.look.zoom`) of a `(block, name)` pair the settings crate declares; the names are defined there once.
fn full_key((block, name): (&str, &str)) -> String {
    format!("fs.{block}.{name}")
}

/// A size in percent of the style's own (100 = unchanged).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Percent(u16);

impl Percent {
    /// The style's own size.
    pub const WHOLE: Self = Self(100);

    fn factor(self) -> f32 {
        f32::from(self.0) / 100.0
    }
}

/// The numbers of the scale, shipped as data (`data/scale.toml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScaleRules {
    compact: Percent,
}

impl ScaleRules {
    /// The shipped rules.
    ///
    /// # Panics
    /// When the shipped file is not what it says it is (a test reads it).
    pub fn shipped() -> Self {
        let table: toml::Table = include_str!("../data/scale.toml")
            .parse()
            .expect("data/scale.toml is TOML");
        let number = |name: &str| {
            let n = table.get(name).and_then(toml::Value::as_integer);
            u16::try_from(n.expect(name)).expect("a percent")
        };
        Self {
            compact: Percent(number("compact")),
        }
    }
}

/// How much bigger or smaller a window is than its style: the density (compact) and the zoom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scale {
    density: Percent,
    zoom: Percent,
}

impl Scale {
    /// The style's own sizes.
    pub const UNCHANGED: Self = Self {
        density: Percent::WHOLE,
        zoom: Percent::WHOLE,
    };

    /// The same scale with `compact` on or off (on = the density of `rules`).
    #[must_use]
    pub fn compact(self, on: bool, rules: &ScaleRules) -> Self {
        let density = if on { rules.compact } else { Percent::WHOLE };
        Self { density, ..self }
    }

    /// The same scale with another zoom.
    #[must_use]
    pub fn zoomed(self, zoom: Percent) -> Self {
        Self { zoom, ..self }
    }

    /// The factor of the spacing tokens: density and zoom.
    pub fn spacing_factor(&self) -> f32 {
        self.density.factor() * self.zoom.factor()
    }

    /// The factor of the text sizes: the zoom only.
    pub fn text_factor(&self) -> f32 {
        self.zoom.factor()
    }
}

impl StyleTheme {
    /// The same theme with its text and spacing sizes scaled (Decorator: only sizes change; the unchanged scale returns it as it was).
    #[must_use]
    pub fn scaled(mut self, scale: &Scale) -> Self {
        if *scale == Scale::UNCHANGED {
            return self;
        }
        let (text, space) = (scale.text_factor(), scale.spacing_factor());
        let t = &mut self.typography;
        for size in [
            &mut t.text_xs,
            &mut t.text_sm,
            &mut t.text_base,
            &mut t.text_lg,
            &mut t.text_xl,
            &mut t.text_2xl,
        ] {
            *size *= text;
        }
        self.spacing = SpacingTokens::with_base(self.spacing.space_1 * space);
        self
    }
}

static CURRENT: RwLock<Scale> = RwLock::new(Scale::UNCHANGED);

/// The scale the process draws with (the style bundles take it).
pub fn current_scale() -> Scale {
    *CURRENT.read().unwrap_or_else(PoisonError::into_inner)
}

/// Chooses the scale of the process; the next bundle of a style is made with it.
pub fn use_scale(scale: Scale) {
    *CURRENT.write().unwrap_or_else(PoisonError::into_inner) = scale;
}

/// Applies `fs.look.compact` and `fs.look.zoom` to the running window.
#[derive(Debug)]
pub struct ScaleFollows {
    css: String,
    rules: ScaleRules,
    /// The kind `fs.look.zoom` is declared with: the one source of the bounds (`None`: the program does not declare it).
    zoom: Option<DeclaredKind>,
    seen: Mutex<Scale>,
}

impl ScaleFollows {
    /// Follows the settings; `css` is the host's sheet as for `StyleFollows::new`; the density is the shipped data and `zoom` is the
    /// declared kind of `fs.look.zoom` (its range is what the reader accepts; `None` = no zoom is followed).
    pub fn new(css: &str, zoom: Option<DeclaredKind>) -> Self {
        Self {
            css: css.to_owned(),
            rules: ScaleRules::shipped(),
            zoom,
            seen: Mutex::new(current_scale()),
        }
    }

    /// The scale a setting `key` with `value` asks for, `None` for an unknown key, a value of another kind or one out of the bounds.
    fn asked(&self, seen: Scale, key: &str, value: &Value) -> Option<Scale> {
        if key == full_key(COMPACT) {
            let Value::Flag(on) = value else { return None };
            return Some(seen.compact(*on, &self.rules));
        }
        if key == full_key(ZOOM) {
            // the declaration decides what fits (type and range); only a whole number inside it is a percent
            self.zoom.as_ref().filter(|k| k.fits(value))?;
            let Value::Whole(n) = value else { return None };
            return Some(seen.zoomed(Percent(u16::try_from(*n).ok()?)));
        }
        None
    }

    /// The value a setting has when the window starts: only the scale of the process is set (the window is not up yet, `launch`
    /// makes its bundle with it).
    pub fn start(&self, key: &str, value: &Value) {
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(next) = self.asked(*seen, key, value) {
            *seen = next;
            use_scale(next);
        }
    }

    /// A setting `key` has `value` now. True when the scale of the window changed (the style is made again and the view is asked to
    /// be built again); an unknown key, a value of another kind or one out of the bounds changes nothing.
    pub fn apply(&self, key: &str, value: &Value) -> bool {
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(next) = self.asked(*seen, key, value).filter(|n| n != &*seen) else {
            return false;
        };
        *seen = next;
        use_scale(next);
        // the tokens are made again for the style and appearance in use
        let dark = blinc_theme::ThemeState::get().scheme() == blinc_theme::ColorScheme::Dark;
        crate::set_style(current_style(), dark, &self.css);
        if BlincContextState::is_initialized() {
            BlincContextState::get().request_rebuild();
        }
        true
    }
}

impl OnChange for ScaleFollows {
    fn changed(&self, change: &Change) {
        self.apply(change.key.as_str(), &change.after.value);
    }
}

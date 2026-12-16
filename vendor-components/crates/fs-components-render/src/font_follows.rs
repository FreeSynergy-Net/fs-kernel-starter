//! The font of a running window follows the setting `fs.look.font`.
//!
//! Pattern: Observer ([`FontFollows`] is an `fs_settings::OnChange`, the shape of `StyleFollows` and `ScaleFollows`). The decision
//! (`apply`) is a plain function of key and value. A word that is none of the declared choices changes nothing. A family that cannot
//! be loaded keeps the style's own fonts (never empty text) and is said once through the reader's `say` (stderr by default).

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

use blinc_core::BlincContextState;
use fs_components_styles::current_style;
use fs_settings::{Change, DeclaredKind, FONT, OnChange, Value};

use crate::font::{FontChoice, FontRules, InstalledFonts, SystemFonts, current_font, use_font};

/// The full key of a setting (owner `fs`, block and name as the constants of `fs_settings` give them).
fn full_key((block, name): (&str, &str)) -> String {
    format!("fs.{block}.{name}")
}

type Say = Box<dyn Fn(&str) + Send + Sync>;

/// Applies `fs.look.font` to the running window.
pub struct FontFollows {
    css: String,
    rules: FontRules,
    declared: Option<DeclaredKind>,
    fonts: Box<dyn InstalledFonts>,
    say: Say,
    said: Mutex<BTreeSet<String>>,
    seen: Mutex<FontChoice>,
}

impl std::fmt::Debug for FontFollows {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FontFollows")
            .field("css", &self.css)
            .finish_non_exhaustive()
    }
}

impl FontFollows {
    /// Follows the settings; `css` is the host's sheet as for `StyleFollows::new`; `declared` is the declared kind of `fs.look.font`
    /// (the one source of the choice words; `None` = no font is followed), the family names are the shipped data, the fonts those of
    /// the system.
    pub fn new(css: &str, declared: Option<DeclaredKind>) -> Self {
        Self::with(
            css,
            declared,
            Box::new(SystemFonts),
            Box::new(|line| eprintln!("fs-components-render: {line}")),
        )
    }

    /// As [`Self::new`], with the fonts that can be loaded and the way a problem is said chosen by the caller.
    pub fn with(
        css: &str,
        declared: Option<DeclaredKind>,
        fonts: Box<dyn InstalledFonts>,
        say: Say,
    ) -> Self {
        Self {
            css: css.to_owned(),
            rules: FontRules::shipped(),
            declared,
            fonts,
            say,
            said: Mutex::new(BTreeSet::new()),
            seen: Mutex::new(current_font()),
        }
    }

    /// The font a setting `key` with `value` asks for: `None` for an unknown key, a value of another kind or a word that is no choice
    /// (nothing changes); the style's own fonts when the family cannot be loaded (said once).
    fn asked(&self, key: &str, value: &Value) -> Option<FontChoice> {
        let font_key = full_key(FONT);
        let (true, Value::Choice(word)) = (key == font_key, value) else {
            return None;
        };
        // the declaration decides which words are choices; the data only knows the family behind a word
        self.declared.as_ref().filter(|k| k.fits(value))?;
        let choice = self.rules.choice(word)?;
        let Some(family) = choice.family() else {
            return Some(choice);
        };
        if self.fonts.has(family) {
            return Some(choice);
        }
        let first_time = self
            .said
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(family.to_owned());
        if first_time {
            (self.say)(&format!(
                "the font family \"{family}\" (setting {font_key} = {word}) cannot be loaded; the window keeps the style's own fonts"
            ));
        }
        Some(FontChoice::Own)
    }

    /// The value a setting has when the window starts: only the font of the process is set (`launch` makes its bundle with it).
    pub fn start(&self, key: &str, value: &Value) {
        if let Some(next) = self.asked(key, value) {
            *self.seen.lock().unwrap_or_else(PoisonError::into_inner) = next.clone();
            use_font(next);
        }
    }

    /// A setting `key` has `value` now. True when the font of the window changed (the style is made again and the view is asked to
    /// be built again).
    pub fn apply(&self, key: &str, value: &Value) -> bool {
        let Some(next) = self.asked(key, value) else {
            return false;
        };
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        if *seen == next {
            return false;
        }
        *seen = next.clone();
        use_font(next);
        // the tokens are made again for the style and appearance in use
        let dark = blinc_theme::ThemeState::get().scheme() == blinc_theme::ColorScheme::Dark;
        crate::set_style(current_style(), dark, &self.css);
        if BlincContextState::is_initialized() {
            BlincContextState::get().request_rebuild();
        }
        true
    }
}

impl OnChange for FontFollows {
    fn changed(&self, change: &Change) {
        self.apply(change.key.as_str(), &change.after.value);
    }
}

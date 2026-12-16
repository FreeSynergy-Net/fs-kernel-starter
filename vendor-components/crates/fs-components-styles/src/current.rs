//! The style the process draws with now.
//!
//! Pattern: none — one process-wide value (the chosen `&'static Style`). Why here: the colours and the icon set of a
//! style are read by widgets that do not know the window (`fs-components-widgets` icons), and the window may change the style while
//! it runs; the Blinc theme is changed by `fs_components_render::set_style`, which sets this value too.

use std::sync::{PoisonError, RwLock};

use crate::style::{Style, StyleId, style};

/// The style in use; `None` is Admin, until one is chosen.
static CURRENT: RwLock<Option<&'static Style>> = RwLock::new(None);

/// The built-in style in use now (for a theme of a file: the one it is derived from); [`StyleId::Admin`] until one is said.
pub fn current_style() -> StyleId {
    current_look().id
}

/// The whole style in use now, a theme of a file included.
pub fn current_look() -> &'static Style {
    let chosen = *CURRENT.read().unwrap_or_else(PoisonError::into_inner);
    chosen.unwrap_or_else(|| style(StyleId::Admin))
}

/// Say which style is in use. A widget that is built afterwards reads its colours and icons from it.
pub fn set_current_style(id: StyleId) {
    set_current_look(style(id));
}

/// [`set_current_style`] for any style, a theme of a file included.
pub fn set_current_look(look: &'static Style) {
    *CURRENT.write().unwrap_or_else(PoisonError::into_inner) = Some(look);
}

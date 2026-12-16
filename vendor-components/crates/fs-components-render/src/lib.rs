//! `fs-components-render`: what a window and a picture have in common, and the picture itself.
//!
//! [`bundle`] and [`register_fonts`] set up theme and fonts; [`draw_to_png`] draws an element
//! without a window. It knows no workbench and no app, so both may depend on it (ADR 0043 §4).
//!
//! Pattern: none — this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

mod diag;
mod error;
mod font;
mod font_follows;
mod mono;
mod offscreen;
mod scale;
mod setup;
mod style_follows;
mod style_theme;

pub use diag::{
    LOST_PREFIX as DEVICE_LOST_PREFIX, PREFIX as UNCAPTURED_ERROR_PREFIX, device_lost_line,
    report_gpu_log, report_uncaptured_errors, stage as gpu_stage, uncaptured_error_line,
};
pub use error::RenderError;
pub use font::{
    FontChoice, FontRules, InstalledFonts, STYLE_OWN, SystemFonts, current_font, use_font,
};
pub use font_follows::FontFollows;
pub use mono::{MonoFace, installed_mono_face};
pub use offscreen::{Canvas, draw_to_png, picture_scheme};
pub use scale::{Percent, Scale, ScaleFollows, ScaleRules, current_scale, use_scale};
pub use setup::{bundle, ensure_context_state, host_theme_bundle, init_host_theme, register_fonts};
pub use style_follows::StyleFollows;
pub use style_theme::{
    StyleTheme, chosen_color_scheme, chosen_style, set_style, style_bundle, style_bundle_of,
    use_color_scheme, use_style, use_style_of,
};

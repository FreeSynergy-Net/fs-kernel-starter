//! Theme and fonts, the same for a window and a picture.
//!
//! Pattern: Facade over Blinc's theme and font set-up — one function builds the theme bundle (the component library's sheet plus
//! the caller's sheet, which uses theme variables only).

use std::sync::{Arc, Mutex, Once, PoisonError};

use blinc_core::reactive::global_graph;
use blinc_core::{BlincContextState, HookState};

use blinc_theme::ThemeBundle;

/// The theme bundle: the component library's sheet and `css`, on the platform's theme.
///
/// When the program chose a style with [`crate::use_style`], the bundle is that style's (window and picture alike).
pub fn bundle(css: &str) -> ThemeBundle {
    match crate::chosen_style() {
        Some(_) => crate::style_bundle_of(fs_components_styles::current_look(), css),
        None => host_theme_bundle()
            .with_css(fs_components_styles::styles::control_tokens::TOKENS.to_owned())
            .with_css(fs_components_styles::styles::block_tokens::sheet(
                fs_components_styles::style(fs_components_styles::StyleId::Admin),
            ))
            .with_css(fs_components_styles::styles::colour_roles::sheet(
                fs_components_styles::StyleId::Admin,
            ))
            .with_css(css.to_owned()),
    }
}

/// The theme bundle of the host OS (Adwaita, Fluent, Aqua ...) with the component library's sheet.
///
/// Since upstream commit 987b1175 `blinc_cn::cn_bundle()` is the Universal Hybrid theme on every platform; this is what it
/// was before, so every platform keeps its own look. Whether Hybrid becomes the default is a strategy decision, not made
/// here. Defined once: windows, pictures and the test helpers of all components call this.
pub fn host_theme_bundle() -> ThemeBundle {
    blinc_theme::platform_theme_bundle().with_css(blinc_cn::cn_styles::CN_STYLES)
}

/// Installs the host-OS theme as the global theme state, in the scheme the system reports: what `fs_components_render::init_host_theme()` did
/// before Blinc made it Hybrid (see [`host_theme_bundle`]). For tests and small tools that need a theme and no more.
pub fn init_host_theme() {
    blinc_theme::ThemeState::init(
        host_theme_bundle(),
        blinc_theme::detect_system_color_scheme(),
    );
}

/// Fonts for symbols the system may lack: Blinc's bundled emoji subset (the upstream exception of ADR 0089). Once per
/// process: each registration would add the font again.
///
/// No other font is registered: this crate carries no font in its binary (ADR 0089). Craft's mono face is the first installed
/// of `styles::craft::MONO` (`JetBrains Mono` when installed through fs-software, then our own list of mono faces, then the
/// generic `monospace`). With Craft chosen, a missing mono face is reported once per process (here and in [`crate::use_style`]).
pub fn register_fonts() {
    static ONCE: Once = Once::new();
    ONCE.call_once(blinc_noto_emoji::register);
    if crate::chosen_style() == Some(fs_components_styles::StyleId::Craft) {
        crate::mono::warn_when_missing();
    }
}

/// Makes sure Blinc's process-wide context state is set up, exactly once, whoever asks first and from whatever thread.
///
/// Blinc's `init` panics when called a second time, and "is it set up?" followed by "set it up" is not atomic; two threads
/// (two tests of one binary, a picture and a window) could both pass the check. The one lock here makes the pair atomic.
pub fn ensure_context_state() {
    static SETUP: Mutex<()> = Mutex::new(());
    let _one_at_a_time = SETUP.lock().unwrap_or_else(PoisonError::into_inner);
    if !BlincContextState::is_initialized() {
        BlincContextState::init(
            global_graph(),
            Arc::new(Mutex::new(HookState::new())),
            Arc::new(std::sync::atomic::AtomicBool::new(false)),
        );
    }
}

//! An icon by its NAME: the chosen icon theme first, our built-in set when the theme does not have it.
//!
//! Pattern: Chain of responsibility — theme (freedesktop Icon Theme Specification, with inheritance), then the
//! built-in glyph of the same name (`Glyph::from_icon_name`), then the glyph of an unknown file. One place for every
//! program (ADR 0066); `icon` stays as it was and draws a glyph directly.
//!
//! Deprecated path: the functions taking a `&str` and the global choice. The theme is asked through the port [`Icons`]
//! ([`ChosenIcons`]); the built-in glyph stays the second link until the shipped set has its names.

use std::sync::{Arc, PoisonError, RwLock};

use blinc_layout::div::{Div, div};
use blinc_layout::svg::svg;
use fs_components_styles::{IconLookup, IconPicture, IconSize, Icons, MissingIcon, Svg};

use crate::icon::{Glyph, Tone, icon_stroked, tone_colour};
use crate::icon_theme::IconTheme;

/// The name object lives with the port of the icon sets (`fs_components_styles::icon_lookup`); this is its path since 0.5.0.
pub use fs_components_styles::IconName;

static CHOSEN: RwLock<Option<Arc<IconTheme>>> = RwLock::new(None);

/// Choose the icon theme names are looked up in; `None` = the built-in set only (the default).
pub fn set_icon_theme(theme: Option<IconTheme>) {
    *CHOSEN.write().unwrap_or_else(PoisonError::into_inner) = theme.map(Arc::new);
}

fn chosen() -> Option<Arc<IconTheme>> {
    CHOSEN
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// The source of an SVG of a theme that is drawn as it is: Blinc paints a whole picture in the colour of the text
/// unless the source names `currentColor`, so an invisible dot that does is added to a coloured picture.
pub(crate) fn kept_colours(source: &str) -> String {
    if source.contains("currentColor") {
        return source.to_string();
    }
    match source.rfind("</svg>") {
        Some(end) => format!(
            "{}<path d=\"M0 0h.01\" fill=\"currentColor\" fill-opacity=\"0\"/>{}",
            &source[..end],
            &source[end..]
        ),
        None => source.to_string(),
    }
}

/// Pattern: Adapter — the theme chosen for this process ([`set_icon_theme`]) behind the port [`Icons`]; no choice, no icon.
pub struct ChosenIcons;

impl Icons for ChosenIcons {
    fn icon(&self, name: IconName, size: IconSize) -> IconLookup {
        chosen().map_or_else(
            || IconLookup::Missing(MissingIcon::new(name)),
            |theme| theme.icon(name, size),
        )
    }
}

/// The vector picture `set` has for `name` (a `png` is not drawn here).
#[must_use]
pub fn vector_of(set: &dyn Icons, name: IconName, px: f32) -> Option<Svg> {
    match set.icon(name, IconSize::of_layout(px)) {
        IconLookup::Found(found) => match found.picture() {
            IconPicture::Vector(picture) => Some(picture.clone()),
            _ => None,
        },
        IconLookup::Missing(_) => None,
    }
}

/// `picture` of a set, `px` pixels square: in `tone` where it takes the colour of the text, else in its own colours.
#[must_use]
pub fn svg_element(picture: &Svg, px: f32, tone: Tone) -> Div {
    let drawn = svg(kept_colours(picture.as_str())).size(px, px);
    let drawn = if picture.takes_text_colour() {
        drawn.color(tone_colour(tone, None))
    } else {
        drawn
    };
    div().flex_shrink_0().child(drawn)
}

/// The icon called `name` (`edit-copy`, `folder`, `text-x-generic` ...), `px` pixels square.
pub fn icon_named(name: &str, px: f32, tone: Tone) -> Div {
    icon_named_stroked(name, px, tone, None)
}

/// Like [`icon_named`] with a built-in line at least `least` device pixels wide (see [`icon_stroked`]); an icon of the theme
/// keeps its own drawing. For small symbols on a dark ground, where the style's thin line is too faint.
pub fn icon_named_stroked(name: &str, px: f32, tone: Tone, least: Option<f32>) -> Div {
    let themed = IconName::parse(name)
        .ok()
        .and_then(|asked| vector_of(&ChosenIcons, asked, px));
    if let Some(picture) = themed {
        return svg_element(&picture, px, tone);
    }
    div().flex_shrink_0().child(icon_stroked(
        Glyph::from_icon_name(name).unwrap_or(Glyph::FileUnknown),
        px,
        tone,
        least,
    ))
}

/// Like [`icon_named_stroked`], but `None` when neither the chosen theme nor the built-in set knows the name: for a symbol beside a
/// word, where no picture is better than the picture of an unknown file.
#[must_use]
pub fn known_icon_stroked(name: IconName, px: f32, tone: Tone, least: Option<f32>) -> Option<Div> {
    let known = vector_of(&ChosenIcons, name, px).is_some()
        || Glyph::from_icon_name(name.as_str()).is_some();
    known.then(|| icon_named_stroked(name.as_str(), px, tone, least))
}

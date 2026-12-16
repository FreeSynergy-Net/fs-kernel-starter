//! The small drawings of the plan screens, our own, named as the freedesktop icon names they stand for.
//!
//! Pattern: Flyweight table — a name in, an outline drawing out (24 x 24, a line in the colour of the text, so one
//! drawing serves the dark and the light theme; the `-symbolic` kind of icon). A name not in the table draws nothing.
//!
//! Deprecated path: icons come from a set outside the code. [`has_icon`] and [`plan_icon`] are facades that ask the
//! chosen theme first and then this table behind the port `Icons` (Adapter); the table goes when the set has its names.

use blinc_layout::div::{Div, div};
use fs_components_core::icon_named::{ChosenIcons, svg_element, vector_of};
use fs_components_styles::{
    FoundIcon, IconLookup, IconName, IconPicture, IconSize, Icons, MissingIcon, Svg,
};

use crate::icon::Tone;

/// The inner part of the drawing called `name`.
fn shapes(name: &str) -> Option<&'static str> {
    Some(match name {
        "emblem-default" => {
            "<rect x='4' y='4' width='16' height='16' rx='4'/><path d='M8 12l3 3 5-6'/>"
        }
        "mail-inbox" => "<path d='M3 13h5l1 3h6l1-3h5'/><path d='M5 5h14l2 8v6H3v-6z'/>",
        "starred" => {
            "<path d='M12 3l2.7 5.6 6.1.9-4.4 4.3 1 6.1L12 17l-5.4 2.9 1-6.1L3.2 9.5l6.1-.9z'/>"
        }
        "x-office-calendar" => {
            "<rect x='3' y='5' width='18' height='16' rx='3'/><path d='M3 10h18M8 3v4M16 3v4'/>"
        }
        "view-list" => "<path d='M12 3l9 5-9 5-9-5z'/><path d='M3 13l9 5 9-5'/>",
        "folder" => {
            "<rect x='3' y='4' width='18' height='5' rx='1'/><path d='M5 9v10h14V9M10 13h4'/>"
        }
        "emblem-ok" => "<rect x='4' y='3' width='16' height='18' rx='3'/><path d='M8 12l3 3 5-6'/>",
        "view-grid" => {
            "<rect x='3' y='3' width='7' height='18' rx='2'/><rect x='14' y='3' width='7' height='11' rx='2'/>"
        }
        _ => return None,
    })
}

/// Pattern: Adapter — the drawings above behind the port [`Icons`].
struct PlanDrawings;

impl Icons for PlanDrawings {
    fn icon(&self, name: IconName, _size: IconSize) -> IconLookup {
        std::iter::successors(Some(name), |wider| wider.shorter())
            .find_map(|candidate| {
                let inner = shapes(candidate.as_str())?;
                let source = format!(
                    "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'>{inner}</svg>"
                );
                let picture = Svg::new(&source.replace('\'', "\""))?;
                Some(FoundIcon::new(name, candidate, IconPicture::Vector(picture)))
            })
            .map_or_else(
                || IconLookup::Missing(MissingIcon::new(name)),
                IconLookup::Found,
            )
    }
}

/// The picture of `name`: the chosen theme, else our drawing.
fn picture(name: &str, px: f32) -> Option<Svg> {
    let name = IconName::parse(name).ok()?;
    vector_of(&ChosenIcons, name, px).or_else(|| vector_of(&PlanDrawings, name, px))
}

/// Whether the plan screens draw an icon of this name.
#[must_use]
pub fn has_icon(name: &str) -> bool {
    picture(name, 24.0).is_some()
}

/// The icon called `name`, `px` pixels square, in a muted colour; empty for a name neither set has.
pub fn plan_icon(name: &str, px: f32) -> Div {
    picture(name, px).map_or_else(div, |found| svg_element(&found, px, Tone::Muted))
}

#[cfg(test)]
mod tests {
    use super::*;

    // `icons_kit` needs a held name and a held longer form of it; this table has no such pair, so its rules are asked here.
    #[test]
    fn the_drawings_answer_by_name_fall_back_and_say_what_is_missing() {
        let ask = |name| PlanDrawings.icon(IconName::new(name), IconSize::pixels(16));
        assert!(matches!(ask("mail-inbox"), IconLookup::Found(f) if f.is_exact()));
        assert!(matches!(
            ask("mail-inbox-symbolic"),
            IconLookup::Found(f) if f.answered_as() == IconName::new("mail-inbox")
        ));
        assert!(matches!(ask("nothing-here"), IconLookup::Missing(_)));
        assert!(!has_icon("not a name"));
    }
}

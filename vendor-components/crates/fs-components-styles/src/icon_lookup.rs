//! The way from an icon name into an icon set, which is data outside the code.
//!
//! Pattern: Port + Adapter — [`Icons`] is the one question "the icon of this name"; a set (a theme folder of the freedesktop Icon
//! Theme Specification, later an embedded one) is an adapter. The answer is an object: found with its picture, or missing with the
//! name; never a path. `icons_kit` checks an adapter. Drawing is not done here.

use std::sync::Arc;

use crate::icon_name::IconName;

/// The eight bytes every PNG starts with.
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// The size an icon is wanted at, in whole pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IconSize(u32);

impl IconSize {
    /// `pixels` square; nothing is smaller than one pixel.
    #[must_use]
    pub const fn pixels(pixels: u32) -> Self {
        Self(if pixels == 0 { 1 } else { pixels })
    }

    /// The size of a place in a layout, rounded to whole pixels.
    #[must_use]
    // A negative or huge length of a layout saturates, which is what is wanted.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn of_layout(length: f32) -> Self {
        Self::pixels(length.round() as u32)
    }

    /// The pixels, for the matching of the specification.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// An SVG picture of a set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Svg(Arc<str>);

impl Svg {
    /// `source` if it is an SVG document.
    #[must_use]
    pub fn new(source: &str) -> Option<Self> {
        source.contains("<svg").then(|| Self(source.into()))
    }

    /// The document, for the toolkit that draws it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether the picture is drawn in the colour of the text around it (it names `currentColor`) and not in its own colours.
    #[must_use]
    pub fn takes_text_colour(&self) -> bool {
        self.0.contains("currentColor")
    }
}

/// A PNG picture of a set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Png(Arc<[u8]>);

impl Png {
    /// `bytes` if they start as a PNG does.
    #[must_use]
    pub fn new(bytes: Vec<u8>) -> Option<Self> {
        bytes.starts_with(PNG_SIGNATURE).then(|| Self(bytes.into()))
    }

    /// The file's bytes, for the decoder.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// The picture of an icon: the two forms we read of those the Icon Theme Specification allows.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IconPicture {
    /// Lines and areas.
    Vector(Svg),
    /// Pixels.
    Raster(Png),
}

/// An icon a set has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundIcon {
    asked: IconName,
    answered: IconName,
    picture: IconPicture,
}

impl FoundIcon {
    /// The answer to `asked`: the set's icon `answered` (the same name, or the shorter one it fell back to) with its picture.
    #[must_use]
    pub const fn new(asked: IconName, answered: IconName, picture: IconPicture) -> Self {
        Self {
            asked,
            answered,
            picture,
        }
    }

    /// The name that was asked for.
    #[must_use]
    pub const fn asked(&self) -> IconName {
        self.asked
    }

    /// The name of the icon that answers.
    #[must_use]
    pub const fn answered_as(&self) -> IconName {
        self.answered
    }

    /// Whether the set has the very name asked for.
    #[must_use]
    pub fn is_exact(&self) -> bool {
        self.asked == self.answered
    }

    /// What to draw.
    #[must_use]
    pub const fn picture(&self) -> &IconPicture {
        &self.picture
    }
}

/// An icon a set does not have: a gap to show and to report, never a silent nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissingIcon(IconName);

impl MissingIcon {
    /// No icon for `name`.
    #[must_use]
    pub const fn new(name: IconName) -> Self {
        Self(name)
    }

    /// The name that was asked for.
    #[must_use]
    pub const fn name(self) -> IconName {
        self.0
    }
}

/// What a set answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IconLookup {
    /// The set has it.
    Found(FoundIcon),
    /// The set has nothing for the name.
    Missing(MissingIcon),
}

/// Pattern: Port — an icon set answers for an icon name.
///
/// The rules (checked by `icons_kit`): the exact name wins; a name with dashes that the set does not have falls back to its
/// shorter form (`edit-copy-symbolic` to `edit-copy`, Icon Naming Specification) and the answer says so; a size never turns a held
/// icon into a missing one (the closest is taken); the same question gets the same answer.
pub trait Icons {
    /// The icon `name` at `size`.
    fn icon(&self, name: IconName, size: IconSize) -> IconLookup;
}

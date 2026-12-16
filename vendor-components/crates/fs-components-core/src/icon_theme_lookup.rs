//! An icon theme folder answers for an icon name.
//!
//! Pattern: Adapter — the existing search of the Icon Theme Specification (a name to a path) behind the port [`Icons`] (a picture
//! or a gap). Which shorter names may answer is the name's own rule ([`IconName::shorter`]).

use std::path::Path;

use fs_components_styles::{
    FoundIcon, IconLookup, IconName, IconPicture, IconSize, Icons, MissingIcon, Png, Svg,
};

use crate::icon_theme::IconTheme;

/// The picture of the file; a file that cannot be read or is not what its ending says is no icon.
fn read(path: &Path) -> Option<IconPicture> {
    if path.extension()? == "svg" {
        Svg::new(&std::fs::read_to_string(path).ok()?).map(IconPicture::Vector)
    } else {
        Png::new(std::fs::read(path).ok()?).map(IconPicture::Raster)
    }
}

impl Icons for IconTheme {
    fn icon(&self, name: IconName, size: IconSize) -> IconLookup {
        std::iter::successors(Some(name), |wider| wider.shorter())
            .find_map(|candidate| Some((candidate, self.find(candidate.as_str(), size.get())?)))
            .and_then(|(answered, path)| Some(FoundIcon::new(name, answered, read(&path)?)))
            .map_or_else(
                || IconLookup::Missing(MissingIcon::new(name)),
                IconLookup::Found,
            )
    }
}

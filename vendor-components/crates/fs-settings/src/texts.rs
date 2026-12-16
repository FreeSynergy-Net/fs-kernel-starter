//! The words of this crate. The names, descriptions and choices of the shell settings are text objects
//! (`catalog/texts.as2.json`, named by `catalog/settings.toml`); everything else is `MessageFormat` 2 next to the code
//! (`en.mf2`, `de.mf2`). [`TEXT_EN`] and [`TEXT_DE`] also carry the text objects under the derived keys
//! ([`crate::Declaration::label_key`]), written by `build.rs`, for readers that ask by key.
//!
//! Pattern: Adapter (build time) – one source, the old keys are a second way to it.

use fs_components_words::{CommonTexts, Templates, TextsError, add_texts};

/// The English file.
pub const TEXT_EN: &str = concat!(
    include_str!("texts/en.mf2"),
    include_str!(concat!(env!("OUT_DIR"), "/named.en.mf2"))
);

/// The German file.
pub const TEXT_DE: &str = concat!(
    include_str!("texts/de.mf2"),
    include_str!(concat!(env!("OUT_DIR"), "/named.de.mf2"))
);

/// Puts the text objects of the shell settings into `set`, beside the shared words. A host does this once:
/// `common_texts()`, then this, then `CommonSets::default().with(set)`.
///
/// # Errors
/// [`TextsError`]: a name is in `set` already (or the shipped file is broken; the tests read it).
pub fn add_setting_texts(set: &mut CommonTexts) -> Result<(), TextsError> {
    add_texts(set, include_str!("../catalog/texts.as2.json"), &Templates)
}

//! The files of the block contract, compiled in: what a build reads is what the tag holds.
//!
//! Pattern: Facade - one door to the contract files; no behaviour, the reader is `fs-components-catalog` (`BlockCatalog::read`),
//! which re-exports both constants.
//!
//! A new file in `blocks/` is added to [`BLOCK_FILES`]; the test `embedded` of `fs-components-catalog` fails until it is.

#![forbid(unsafe_code)]

/// The text of `contract/contract.toml`.
pub const CONTRACT: &str = include_str!("../contract.toml");

/// One entry per file: its name and its text.
macro_rules! blocks {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../blocks/", $name)))),*]
    };
}

/// Every `contract/blocks/*.toml` as `(file name, text)`, in file name order (the order the contract reads them in).
pub const BLOCK_FILES: &[(&str, &str)] = blocks![
    "dialogs.toml",
    "fields.toml",
    "frames.toml",
    "general.toml",
    "programs.toml",
    "widgets.toml",
];

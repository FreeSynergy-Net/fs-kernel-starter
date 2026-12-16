//! [`language_files!`](crate::language_files): the `TEXTS` constant of a crate that has an English and a German file.
//!
//! Pattern: Factory method (as a declarative macro, because `include_str!` has to run in the caller) – from the two paths it
//! makes the list of [`Source`](crate::Source)s, English first.

/// The English and the German text file of a crate, embedded, as `&[Source; 2]`.
///
/// The paths are read like in `include_str!`: relative to the file that calls the macro.
///
/// ```ignore
/// pub const TEXTS: &[Source] = language_files!("texts/en.mf2", "texts/de.mf2");
/// ```
#[macro_export]
macro_rules! language_files {
    ($en:literal, $de:literal) => {
        &[
            $crate::Source {
                language: "en",
                text: ::core::include_str!($en),
            },
            $crate::Source {
                language: "de",
                text: ::core::include_str!($de),
            },
        ]
    };
}

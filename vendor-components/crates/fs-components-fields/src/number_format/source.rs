//! Where the number format of a language comes from.
//!
//! Pattern: Strategy – [`NumberFormatSource`] answers the format of a locale; [`CldrNumberFormats`] reads the CLDR symbols through
//! the same formatter and locale fallback `fs-components-mf2` prints numbers with (`NumberSymbols`), so there is no second table. A
//! host with a fuller profile store (a person's own override) brings its own source on top.

use fs_components_mf2::NumberSymbols;
use fs_components_words::Locale;

use super::format::NumberFormat;

/// Something that knows how a language writes numbers.
pub trait NumberFormatSource: Send + Sync {
    /// The format of `locale`.
    fn format(&self, locale: &Locale) -> NumberFormat;
}

/// The CLDR symbols of the language, as `fs-components-mf2` prints them; a language the data cannot answer for reads in the
/// canonical form.
#[derive(Debug, Clone, Copy, Default)]
pub struct CldrNumberFormats;

impl NumberFormatSource for CldrNumberFormats {
    fn format(&self, locale: &Locale) -> NumberFormat {
        NumberSymbols::of(locale).map_or_else(NumberFormat::canonical_form, |s| {
            NumberFormat::new(s.decimal, s.grouping)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(tag: &str) -> NumberFormat {
        CldrNumberFormats.format(&Locale::parse(tag).unwrap())
    }

    #[test]
    fn each_language_has_its_cldr_separators() {
        assert_eq!(of("en"), NumberFormat::new('.', Some(',')));
        assert_eq!(of("de"), NumberFormat::new(',', Some('.')));
        assert_eq!(of("de-AT").decimal_separator(), ',');
        assert_eq!(of("de-CH").decimal_separator(), '.');
        assert_eq!(of("fr").grouping_separator(), Some('\u{202f}'));
    }
}

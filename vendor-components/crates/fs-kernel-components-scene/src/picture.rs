//! Pattern: Value Object – one finished picture as the interface draws it.

/// Tightly packed rows, top to bottom, four bytes per pixel in the order red, green, blue, alpha, sRGB-encoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    /// Pixels per row.
    pub width: u32,
    /// Rows.
    pub height: u32,
    /// `width * height * 4` bytes.
    pub rgba: Vec<u8>,
}

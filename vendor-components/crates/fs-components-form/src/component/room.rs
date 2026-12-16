//! The room a flat component is built into.
//!
//! Pattern: Value Object – replaces the pair `(f32, f32)`.

/// Pattern: Value Object – width and height in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    /// Logical pixels.
    pub width: f32,
    /// Logical pixels.
    pub height: f32,
}

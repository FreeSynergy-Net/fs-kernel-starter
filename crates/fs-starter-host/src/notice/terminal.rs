//! The terminal as a way to tell: one line on stderr.
//!
//! Pattern: Strategy (a [`Teller`]).

use super::{Notice, Teller};

/// `fs-starter: <sentence>` on stderr.
pub(super) struct Terminal;

impl Teller for Terminal {
    fn tell(&self, notice: &Notice) {
        eprintln!("fs-starter: {}", notice.beside_lines);
    }
}

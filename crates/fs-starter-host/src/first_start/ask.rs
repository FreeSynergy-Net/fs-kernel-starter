//! The question to the person: who are you, and do you agree that this person is made. A port: the terminal answers it in
//! [`super::tty`]; a window cannot ask yet and says so.
//!
//! Pattern: Port (the step asks for a `Birth`, it never knows how the person is asked).

use fs_components_words::Locale;
use fs_forms_run::Coded;

use super::birth::Birth;
use super::names::code;

/// Ask the person for the consent.
pub trait Ask {
    /// The birth the person agreed to.
    ///
    /// # Errors
    /// The code of why there is none: no terminal, a no, no answer.
    fn ask(&mut self, locale: &Locale) -> Result<Birth, Coded>;
}

/// The question of a window start: the window of the host cannot open a form the module person owns without a description of a
/// program (a card for the forms), so it says where the person can answer instead.
#[derive(Clone, Copy, Debug, Default)]
pub struct WindowPending;

impl Ask for WindowPending {
    fn ask(&mut self, _: &Locale) -> Result<Birth, Coded> {
        Err(Coded::new(code::PENDING).with("command", "fs-starter me"))
    }
}

//! The question to the person: who are you, and do you agree that this person is made. A port: the terminal answers it in
//! [`super::tty`]; a window cannot ask yet and says so.
//!
//! Pattern: Port (the step asks for a `Birth`, it never knows how the person is asked).

use fs_components_words::Locale;
use fs_forms_run::Coded;

use super::birth::Birth;

/// Ask the person for the consent.
pub trait Ask {
    /// The birth the person agreed to.
    ///
    /// # Errors
    /// The code of why there is none: no terminal, a no, no answer.
    fn ask(&mut self, locale: &Locale) -> Result<Birth, Coded>;
}

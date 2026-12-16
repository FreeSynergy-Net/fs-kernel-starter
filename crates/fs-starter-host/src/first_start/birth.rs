//! What a birth of `me` is made of: the person's explicit consent and their name (`me.create` is `human_only` and takes ONE required
//! text, `name`). A `Birth` without a yes and a name does not exist, and the name exists only as a [`PersonName`] checked where the
//! human typed it (terminal line or `--name` on their own command line), never taken from anywhere else.
//!
//! Pattern: Value Object; Consent is a capability token only the explicit yes can make; `PersonName` is parsed once (parse, don't validate).

use super::names::{ME_NAME_ARG, NAME_MAX_CHARS};

/// The consent of the person: only [`Reply::of`] makes one, from an explicit yes.
#[derive(Debug, PartialEq, Eq)]
pub struct Consent(());

/// The answer to the question "create this person?".
#[derive(Debug, PartialEq, Eq)]
pub enum Reply {
    /// An explicit yes.
    Yes(Consent),
    /// An explicit no.
    No,
}

impl Reply {
    /// The reply a line says: `yes`/`y` or `no`/`n` (any case); anything else, an empty line included, is no reply (`None`):
    /// there is no default.
    #[must_use]
    pub fn of(line: &str) -> Option<Self> {
        match line.trim().to_lowercase().as_str() {
            "yes" | "y" => Some(Self::Yes(Consent(()))),
            "no" | "n" => Some(Self::No),
            _ => None,
        }
    }
}

/// The name of the person of this installation, as the human typed it: not empty, not longer than [`NAME_MAX_CHARS`], no control character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonName(String);

impl PersonName {
    /// The name `text` says (surrounding blanks are not part of it), or `None` when it is empty, too long or has a control character.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let name = text.trim();
        let fine = !name.is_empty()
            && name.chars().count() <= NAME_MAX_CHARS
            && !name.chars().any(char::is_control);
        fine.then(|| Self(name.to_owned()))
    }
}

impl std::fmt::Display for PersonName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The consent to make the one person of this installation, with their name.
#[derive(Debug, PartialEq, Eq)]
pub struct Birth {
    consent: Consent,
    name: PersonName,
}

impl Birth {
    /// The birth the person agreed to, under `name`.
    #[must_use]
    pub fn new(consent: Consent, name: PersonName) -> Self {
        Self { consent, name }
    }

    /// The arguments of the command: the name (the service stamps who called; the consent is the act itself).
    #[must_use]
    pub fn args(&self) -> Vec<(String, String)> {
        let Consent(()) = self.consent;
        vec![(ME_NAME_ARG.to_owned(), self.name.to_string())]
    }
}

//! What a birth of `me` is made of: the person's explicit consent and nothing else (`me.create` takes no argument; the name comes later
//! as a profile that describes `me`, a card). A `Birth` without a yes does not exist.
//!
//! Pattern: Value Object; Consent is a capability token only the explicit yes can make.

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

/// The consent to make the one person of this installation.
#[derive(Debug, PartialEq, Eq)]
pub struct Birth(Consent);

impl Birth {
    /// The birth the person agreed to.
    #[must_use]
    pub fn new(consent: Consent) -> Self {
        Self(consent)
    }

    /// The arguments of the command: none (the consent is the act itself, the service stamps who called).
    #[must_use]
    pub fn args(&self) -> Vec<(String, String)> {
        let Consent(()) = self.0;
        Vec::new()
    }
}

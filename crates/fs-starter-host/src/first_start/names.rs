//! The named data of the shape the first start talks to: the module, the form, the command and its arguments, the word ids and the
//! codes. ONE place; nothing else in the host spells them. They follow the shape agreed for `fs-module-person` 0.6.4.
//!
//! Pattern: Catalog of names (constants only).

/// The module that keeps the one person of the installation.
pub(crate) const PERSON_MODULE: &str = "person";
/// The form whose records are the anchor `me`: no record means nobody is set up yet.
pub(crate) const ME_FORM: &str = "me";
/// The command (id `<module>.<capability>`) that makes `me`; it is `human_only`, the service stamps who called.
pub(crate) const ME_CREATE: &str = "person.me.create";
/// The form of the module person the window shows, as the module declares it (`name@major.minor`).
pub(crate) const ME_FORM_REF: &str = "me@1.0";
/// The command the person can type to answer an open question on the terminal.
pub(crate) const ME_COMMAND: &str = "fs-starter me";
/// The word the host takes for `fs-starter me`.
pub(crate) const ME_WORD: &str = "me";

/// The one argument of `person.me.create` (a required text: the name of the person).
pub(crate) const ME_NAME_ARG: &str = "name";
/// The longest name of a person the host passes on (characters); the module may take less.
pub(crate) const NAME_MAX_CHARS: usize = 200;
/// The word of `fs-starter me` that gives the name on the command line (the person's own input).
pub(crate) const FLAG_NAME: &str = "--name";

/// How often a question is asked again after an answer that is neither yes nor no (then the step ends, never with a default).
pub(crate) const ASK_ATTEMPTS: usize = 3;

/// The words of the person (ids in `texts/en.mf2` and `texts/de.mf2`).
pub(crate) mod word {
    pub(crate) const ASK_CONFIRM: &str = "host-first-start-ask-confirm";
    pub(crate) const ASK_NAME: &str = "host-first-start-ask-name";
    pub(crate) const NAME_AGAIN: &str = "host-first-start-name-again";
    pub(crate) const ASK_AGAIN: &str = "host-first-start-ask-again";
    pub(crate) const BORN: &str = "host-first-start-born";
    pub(crate) const NOT_SET_UP: &str = "host-first-start-not-set-up";
}

/// The codes this step says (`code key=value`), after the codes of the host.
pub(crate) mod code {
    pub(crate) const PENDING: &str = "first-start-pending";
    pub(crate) const NO_TERMINAL: &str = "first-start-no-terminal";
    pub(crate) const DECLINED: &str = "first-start-declined";
    pub(crate) const NO_NAME: &str = "first-start-no-name";
    pub(crate) const NO_ANSWER: &str = "first-start-no-answer";
    pub(crate) const FAILED: &str = "first-start-failed";
    pub(crate) const UNREACHABLE: &str = "first-start-unreachable";
    pub(crate) const NOT_SET_UP: &str = "person-not-set-up";
    pub(crate) const PRESENT: &str = "first-start-present";
    pub(crate) const BORN: &str = "first-start-born";
    pub(crate) const WAITING_UP: &str = "first-start-module-up";
    pub(crate) const WAITING_DOWN: &str = "first-start-module-down";
    pub(crate) const CONFIRMED: &str = "first-start-confirmed";
    pub(crate) const WINDOW_UNKNOWN: &str = "first-start-window-unknown";
    pub(crate) const WINDOW_NAME: &str = "first-start-window-name";
}

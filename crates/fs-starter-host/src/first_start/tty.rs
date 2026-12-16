//! The question at a terminal: the name of the person, then an explicit yes or no ("This is you"). Never a silent default: an empty line is no answer, and after
//! [`ASK_ATTEMPTS`] answers that are neither yes nor no the step ends without making anybody.
//!
//! What stops a script from answering: nothing in this file can. The check "is this a terminal" is `IsTerminal` on stdin and stdout; a
//! process that allocates a pseudo terminal passes it and can type `yes` (a TTY is not proof of a human). What this file does
//! guarantee: no environment variable or default answers the question, and `Birth` exists only from an explicit yes read here, with a
//! name that the person typed here or gave as `--name` on their own command line (still the person's input, and the terminal check
//! and the seat rule come first). Who may make `me` is decided by the service (`human_only`, the `in_person` stamp of the door), never by this host.
//!
//! Pattern: Adapter (a line reader and a writer in, the port [`Ask`] out); the check "is this a terminal" is a value handed in.

use std::io::{BufRead, IsTerminal, Write};

use fs_components_words::Locale;
use fs_forms_run::Coded;

use super::ask::Ask;
use super::birth::{Birth, PersonName, Reply};
use super::names::{ASK_ATTEMPTS, code, word};
use super::words::said;

/// A person at a terminal (or a scripted input in the tests).
pub struct Console<R, W> {
    input: R,
    output: W,
    terminal: bool,
    /// The name the person typed on their own command line (`--name`), if any: asked for only when there is none.
    given: Option<PersonName>,
}

impl<R: BufRead, W: Write> Console<R, W> {
    /// A console over `input` and `output`; `terminal` says whether a person sits at it.
    pub fn new(input: R, output: W, terminal: bool) -> Self {
        Self {
            input,
            output,
            terminal,
            given: None,
        }
    }

    /// The same console where the person already gave their name on the command line.
    #[must_use]
    pub fn with_name(mut self, name: PersonName) -> Self {
        self.given = Some(name);
        self
    }

    /// The name: the one given on the command line, else a line the person types (at most [`ASK_ATTEMPTS`] tries; an empty line or one
    /// that is no name is asked again, never a default).
    fn name(&mut self, locale: &Locale) -> Result<PersonName, Coded> {
        if let Some(name) = self.given.take() {
            return Ok(name);
        }
        for _ in 0..ASK_ATTEMPTS {
            self.say(&said(word::ASK_NAME, locale));
            let Some(line) = self.line() else {
                return Err(Coded::new(code::NO_ANSWER));
            };
            match PersonName::parse(&line) {
                Some(name) => return Ok(name),
                None => self.say(&said(word::NAME_AGAIN, locale)),
            }
        }
        Err(Coded::new(code::NO_NAME))
    }

    /// One line, or `None` at the end of the input.
    fn line(&mut self) -> Option<String> {
        let mut line = String::new();
        match self.input.read_line(&mut line) {
            Ok(0) | Err(_) => None,
            Ok(_) => Some(line),
        }
    }

    fn say(&mut self, text: &str) {
        // a closed output is the same as no answer: the next read ends the question
        let _ = writeln!(self.output, "{text}");
        let _ = self.output.flush();
    }
}

impl Console<std::io::StdinLock<'static>, std::io::Stdout> {
    /// The terminal of this process (a console only when both ends are a terminal).
    #[must_use]
    pub fn standard() -> Self {
        let terminal = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
        Self::new(std::io::stdin().lock(), std::io::stdout(), terminal)
    }
}

impl<R: BufRead, W: Write> Ask for Console<R, W> {
    fn ask(&mut self, locale: &Locale) -> Result<Birth, Coded> {
        if !self.terminal {
            return Err(Coded::new(code::NO_TERMINAL));
        }
        let name = self.name(locale)?;
        for _ in 0..ASK_ATTEMPTS {
            self.say(&said(word::ASK_CONFIRM, locale));
            let Some(line) = self.line() else {
                return Err(Coded::new(code::NO_ANSWER));
            };
            match Reply::of(&line) {
                Some(Reply::Yes(consent)) => return Ok(Birth::new(consent, name)),
                Some(Reply::No) => return Err(Coded::new(code::DECLINED)),
                None => self.say(&said(word::ASK_AGAIN, locale)),
            }
        }
        Err(Coded::new(code::NO_ANSWER))
    }
}

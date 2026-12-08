//! What `--check-system` writes: the lines, their verdict word, whom a line is about, and the count that decides the exit.
//!
//! Pattern: Value objects + Collecting Parameter (`Report` is handed through the checks and counts what they say).

use std::fmt;

use fs_starter::Exit;

/// What one line of the report says. A closed set; its word and what it counts are decided here and nowhere else.
///
/// Pattern: Value object (the words `ok`, `yellow`, `red` are read by scripts and never change).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    Ok,
    Yellow,
    Red,
}

impl Verdict {
    /// `Red` for a finding that is bad, else `Yellow`.
    pub(crate) fn of_finding(bad: bool) -> Self {
        if bad { Self::Red } else { Self::Yellow }
    }

    fn word(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Yellow => "yellow",
            Self::Red => "red",
        }
    }
}

/// The lines, counted.
#[derive(Default)]
pub(crate) struct Report {
    red: usize,
    yellow: usize,
}

impl Report {
    pub(crate) fn say(&mut self, verdict: Verdict, line: &str) {
        self.red += usize::from(verdict == Verdict::Red);
        self.yellow += usize::from(verdict == Verdict::Yellow);
        println!("{} {line}", verdict.word());
    }

    /// The last line of the run and its exit: 3 with any red, else 0.
    pub(crate) fn done(&self) -> Exit {
        let (verdict, exit) = if self.red > 0 {
            (Verdict::Red, Exit::CONTRACT)
        } else {
            (Verdict::Ok, Exit::DONE)
        };
        println!(
            "{} check-system-done red={} yellow={}",
            verdict.word(),
            self.red,
            self.yellow
        );
        exit
    }
}

/// A free text as one value of a line (quoted, so it can never start a second line or a second pair).
pub(crate) fn val(text: &str) -> String {
    format!("{text:?}")
}

/// Whom a line of a program check is about: `program="x"`, with `frontend="y"` when the package names one.
///
/// Pattern: Value object.
pub(crate) struct Subject<'a> {
    pub(crate) program: &'a str,
    /// `None`: the one frontend the folder has.
    pub(crate) frontend: Option<&'a str>,
}

impl<'a> Subject<'a> {
    /// An empty `frontend` names none.
    pub(crate) fn new(program: &'a str, frontend: &'a str) -> Self {
        Self {
            program,
            frontend: Some(frontend).filter(|f| !f.is_empty()),
        }
    }
}

impl fmt::Display for Subject<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "program={}", val(self.program))?;
        match self.frontend {
            Some(frontend) => write!(f, " frontend={}", val(frontend)),
            None => Ok(()),
        }
    }
}

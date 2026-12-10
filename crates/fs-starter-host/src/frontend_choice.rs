//! The frontend the person chose (`fs.shell.frontend`) meets the word of the start and the frontends the package offers.
//! Order (ADR 0094 4(b)): word > the person's choice > `fs:default` / standard frontend. This file only decides and rewrites the
//! words; reading the choice is [`crate::registered::SettingsStart::frontend`].
//!
//! Pattern: Value Object – the person's stored choice; it is told the word and the offer and answers what the start does.

/// What the start does with the person's choice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Applied {
    /// Nothing chosen, or a word names the frontend: the words stay as they are.
    Keep,
    /// The person's frontend opens.
    Use(String),
    /// The person chose a frontend this package does not offer: the standard one opens, and one line says so.
    NotOffered(String),
}

/// The choice of the person for one program.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct FrontendChoice {
    stored: Option<String>,
}

impl FrontendChoice {
    pub(crate) fn of(stored: Option<String>) -> Self {
        Self { stored }
    }

    /// Tells the choice what the start looks like: `by_word` (a `--frontend` word was written) and the ids the package offers.
    pub(crate) fn applied(&self, by_word: bool, offered: &[String]) -> Applied {
        match (&self.stored, by_word) {
            (Some(id), false) if offered.contains(id) => Applied::Use(id.clone()),
            (Some(id), false) => Applied::NotOffered(id.clone()),
            _ => Applied::Keep,
        }
    }
}

impl Applied {
    /// The line to say, if there is one (stderr, like the other host lines).
    pub(crate) fn line(&self) -> Option<String> {
        match self {
            Self::NotOffered(id) => Some(format!(
                "fs-starter: hint frontend-not-offered id={id} (the standard frontend opens)"
            )),
            Self::Keep | Self::Use(_) => None,
        }
    }

    /// The words of the start with this applied: the frontend the host put in by default is replaced by the chosen one.
    pub(crate) fn words(&self, args: &[String]) -> Vec<String> {
        let Self::Use(id) = self else {
            return args.to_vec();
        };
        let mut out = Vec::with_capacity(args.len() + 2);
        let mut words = args.iter();
        while let Some(w) = words.next() {
            if w == "--frontend" {
                words.next();
            } else {
                out.push(w.clone());
            }
        }
        out.extend(["--frontend".to_owned(), id.clone()]);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offered() -> Vec<String> {
        vec!["simple".into(), "board".into()]
    }

    #[test]
    fn a_word_beats_the_choice() {
        let c = FrontendChoice::of(Some("board".into()));
        assert_eq!(c.applied(true, &offered()), Applied::Keep);
    }

    #[test]
    fn nothing_chosen_keeps_the_words() {
        assert_eq!(
            FrontendChoice::default().applied(false, &offered()),
            Applied::Keep
        );
    }

    #[test]
    fn an_offered_choice_is_used_and_a_foreign_one_is_said() {
        let yes = FrontendChoice::of(Some("board".into())).applied(false, &offered());
        assert_eq!(yes, Applied::Use("board".into()));
        let no = FrontendChoice::of(Some("other".into())).applied(false, &offered());
        assert_eq!(no, Applied::NotOffered("other".into()));
        assert!(no.line().is_some_and(|l| l.contains("other")));
    }

    #[test]
    fn the_default_word_is_replaced_by_the_choice() {
        let words: Vec<String> = ["--program", "tasks", "--frontend", "simple"]
            .map(String::from)
            .to_vec();
        let got = Applied::Use("board".into()).words(&words);
        assert_eq!(
            got,
            ["--program", "tasks", "--frontend", "board"].map(String::from)
        );
        assert_eq!(Applied::Keep.words(&words), words);
    }
}

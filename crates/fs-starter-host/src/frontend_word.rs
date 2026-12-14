//! The word `--frontend=ID` (the form the switch starts a new window with, so an id is never read as a flag): read once, at the edge,
//! into the pair `--frontend ID` the window host knows. The id must be a frontend id (`FrontendId::parse`: lower case letters, digits and
//! `-`, starting with a letter), so it can never be a flag, a path or anything with a blank.
//!
//! Pattern: Adapter (the words in, the words out) with the check inside (parse, don't validate).

use fs_starter::FrontendId;

use crate::frontend_switch_real::FRONTEND_WORD;

/// The words with every `--frontend=ID` turned into `--frontend ID`.
///
/// # Errors
/// `frontend-word-invalid` (with the text after the `=`, only when it has no control characters) when the id is no frontend id.
pub(crate) fn normalized(args: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::with_capacity(args.len() + 1);
    for word in args {
        match word.strip_prefix(FRONTEND_WORD) {
            None => out.push(word.clone()),
            Some(id) => {
                let id = FrontendId::parse(id).ok_or_else(|| {
                    let shown = Some(id).filter(|s| !s.chars().any(char::is_control));
                    format!("frontend-word-invalid: {}", shown.unwrap_or("?"))
                })?;
                out.extend(["--frontend".to_owned(), id.to_string()]);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(w: &[&str]) -> Vec<String> {
        w.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn the_equals_form_becomes_the_pair() {
        let got = normalized(&words(&["--program", "tasks", "--frontend=board"]));
        assert_eq!(
            got,
            Ok(words(&["--program", "tasks", "--frontend", "board"]))
        );
    }

    #[test]
    fn words_without_it_are_unchanged() {
        let args = words(&["--program", "tasks", "--frontend", "board"]);
        assert_eq!(normalized(&args), Ok(args));
    }

    #[test]
    fn an_id_that_could_be_a_flag_or_a_path_is_refused() {
        for bad in ["", "--style", "-x", "../x", "a b", "A", "core", "x\ny"] {
            let got = normalized(&[format!("--frontend={bad}")]);
            let refused = got.expect_err(bad);
            assert!(
                refused.starts_with("frontend-word-invalid"),
                "{bad:?}: {refused}"
            );
            assert!(!refused.contains('\n'), "no control character in the line");
        }
    }
}

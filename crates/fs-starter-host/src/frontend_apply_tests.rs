//! The frontend of a start: word, stored choice, alias, unknown id, nothing stored, and a window that reads no settings.
//!
//! Pattern: none - tests.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_settings::ProgramName;

use super::*;

/// Settings that hold one stored frontend id and count how often they were asked.
struct Chose {
    id: Option<&'static str>,
    asked: Arc<AtomicUsize>,
}

impl SettingsStart for Chose {
    fn open_line(&self, _: &str) -> Option<String> {
        None
    }
    fn wanted(
        &self,
        word: Option<String>,
        _: &ProgramName,
        _: &dyn fs_components_styles::theme_registry::ThemeRegistry,
    ) -> (crate::look::Wanted, Option<String>) {
        (
            crate::look::Wanted {
                word,
                ..crate::look::Wanted::default()
            },
            None,
        )
    }
    fn frontend(&self, program: &ProgramName, installed: &[String]) -> Option<String> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        assert_eq!(program.as_str(), "calendars");
        assert_eq!(
            installed,
            ["calendar", "board", "calendar-week"],
            "the frontends, then the old ids"
        );
        self.id.map(str::to_owned)
    }
}

const SCAFFOLD: &str = "[program]\nname = \"calendars\"\n\n[[frontend]]\nstandard = \"calendar\"\n\n[[frontend]]\nstandard = \"board\"\n\n[[frontend-alias]]\nfrom = \"calendar-week\"\nto = \"calendar\"\n";

/// The frontend the host would open: the words after `apply`, as the window host reads them.
fn opened(
    stored: Option<&'static str>,
    spoken: Option<&str>,
    window_of_the_program: bool,
) -> (String, usize) {
    let asked = Arc::new(AtomicUsize::new(0));
    let dir = tempfile::tempdir().expect("folder");
    std::fs::write(dir.path().join("scaffold.toml"), SCAFFOLD).expect("written");
    let mut args = vec![
        "--description".to_owned(),
        dir.path().to_string_lossy().into_owned(),
    ];
    if let Some(id) = spoken {
        args.extend(["--frontend".to_owned(), id.to_owned()]);
    }
    let named = package::names_frontend(&args);
    let args = package::with_standard_frontend(&args);
    let Ok(Command::Window(c)) = fs_forms_run::parse(&args) else {
        panic!("a window command");
    };
    let registered = Registered::default().settings(Chose {
        id: stored,
        asked: Arc::clone(&asked),
    });
    let program = window_of_the_program.then_some("calendars");
    let (words, c) = apply(
        &args,
        named,
        c,
        &StarterSources::standard(),
        &registered,
        program,
    );
    let Ok(Command::Window(read_back)) = fs_forms_run::parse(&words) else {
        panic!("a window command");
    };
    assert_eq!(
        read_back.frontend, c.frontend,
        "the config matches the words"
    );
    (c.frontend, asked.load(Ordering::SeqCst))
}

#[test]
fn the_stored_choice_of_the_program_opens() {
    assert_eq!(opened(Some("board"), None, true), ("board".to_owned(), 1));
}

#[test]
fn an_old_stored_id_opens_what_the_alias_names() {
    assert_eq!(
        opened(Some("calendar-week"), None, true),
        ("calendar".to_owned(), 1)
    );
}

#[test]
fn an_unknown_stored_id_opens_the_standard_frontend() {
    assert_eq!(
        opened(Some("ghost"), None, true),
        ("calendar".to_owned(), 1)
    );
}

#[test]
fn nothing_stored_opens_the_standard_frontend() {
    assert_eq!(opened(None, None, true), ("calendar".to_owned(), 1));
}

#[test]
fn the_word_on_the_command_line_wins_and_asks_nothing() {
    assert_eq!(
        opened(Some("board"), Some("calendar"), true),
        ("calendar".to_owned(), 0)
    );
}

#[test]
fn a_window_that_is_not_the_program_reads_no_settings() {
    assert_eq!(
        opened(Some("board"), None, false),
        ("calendar".to_owned(), 0)
    );
}

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn the_value_of_the_frontend_pair_is_replaced() {
    let got = with_frontend(&words(&["--program", "tasks", "--frontend", "a"]), "b");
    assert_eq!(got, words(&["--program", "tasks", "--frontend", "b"]));
}

#[test]
fn words_without_the_pair_stay_as_they_are() {
    let args = words(&["--program", "tasks"]);
    assert_eq!(with_frontend(&args, "b"), args);
    let open_end = words(&["--frontend"]);
    assert_eq!(with_frontend(&open_end, "b"), open_end);
}

#[test]
fn the_offer_list_is_the_frontends_of_the_package_the_window_opens() {
    let dir = tempfile::tempdir().expect("folder");
    let words = [
        "--description".to_owned(),
        dir.path().to_string_lossy().into_owned(),
    ];
    let Ok(Command::Window(c)) = fs_forms_run::parse(&words) else {
        panic!("a window command");
    };
    assert_eq!(installed(&c), Vec::<String>::new(), "no package");
    std::fs::write(dir.path().join("scaffold.toml"), SCAFFOLD).expect("written");
    assert_eq!(installed(&c), ["calendar", "board", "calendar-week"]);
}

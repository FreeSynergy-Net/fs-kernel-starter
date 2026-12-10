//! Running a command line: the words are read by `fs-forms-run` (one reader, no second table of options); the host adds its own
//! name, version and help, the exit codes of the starter (`fs_starter::Exit`) and the line of the parts that are pending.
//!
//! Pattern: Adapter: the command of `fs-forms-run` in, an exit code of the starter out.

use std::process::ExitCode;

use fs_forms_run::{Command, Config};
use fs_interfaces::object::LinkPlan;
use fs_settings::{Owner, ProgramName};
use fs_starter::{Exit, SystemPlaces};

use crate::frontend_choice::{Applied, FrontendChoice};
use crate::identity;
use crate::layouts::Layouts;
use crate::program_arg::with_installed;
use crate::registered::{NoSettings, Registered, SettingsStart};
use crate::slots;
use crate::sources::{DeclaredModules, Limits, StarterSources};
use crate::{package, pending, plan_gate, shell};

/// The help text of the host (the words of the window host follow it).
pub const HELP: &str = "fs-starter (--description PATH | --program NAME | NAME | ./PATH) [--frontend ID] [--style NAME] [--sample-data [--sample-now RFC3339]] [--new-instance] [--picture FILE.png [--steps FILE]]\n\
    Opens the window of a program from its description, without building the program.\n\
    --steps FILE (only with --picture) plays the steps of FILE before the picture is taken.\n\
    --sample-data (only this word, never a default) makes the data of every [[source]] from the description itself: test data held in this process, marked as sample data in the status line; no service is started and no place, update hook or mark of the program is taken; nothing is written outside the process.\n\
    --sample-now T (only with --sample-data) takes T (RFC 3339, e.g. 2026-11-25T09:00:00Z) as the now of the view instead of the moment of the sample data; a value that is no RFC 3339 date-time is refused and nothing starts.\n\
    --program NAME takes the installed data package /usr/share/freesynergy/programs/NAME (only a place that passes the system check). Called as fs-NAME (a link to fs-starter) it is the same; another --program is then refused.\n\
    A bare word without a slash is NAME of --program; write a file or folder with its path (./NAME).\n\
    A program is the folder name of the installed package: its scaffold.toml must name the same (else program-name-differs). Another description that names an installed program runs without that program's identity (no window place, no settings, no run mark).\n\
    --new-instance opens one more window of the program next to the running ones (window-2 .. window-9); without it a second start hands its words to the first window. With --picture it takes no place.\n\
fs-starter --list-commands [--modules DIR]\n\
    Lists the commands the host knows: the shared app.* and those of the bundled modules (id, module, version).\n\
fs-starter --check-system [--modules DIR] [--program NAME]... [--description PATH]...\n\
    Checks what is installed and whether it runs: one line per finding, `ok|yellow|red code key=value`; exit 0 (ok, yellow) or 3 (red).\n\
    Starts each module service (and ends it again if it started it), asks its heartbeat, checks that MCP is off.\n\
    The words below are read by the window host (`fs-forms-run`), the one reader of them.\n";

/// The line `--version` prints.
#[must_use]
pub fn version_line() -> String {
    format!("fs-starter {}", env!("CARGO_PKG_VERSION"))
}

/// Run the words after the program name and return the exit code (0 done, 1 failed, 2 wrong words, 3 contract).
#[must_use = "the exit code is the result of the program"]
pub fn run(registered: &Registered, args: &[String]) -> ExitCode {
    run_in(registered, &SystemPlaces::standard(), args)
}

/// [`run`] over the given system places (every read of a system place goes through this value).
pub(crate) fn run_in(registered: &Registered, places: &SystemPlaces, args: &[String]) -> ExitCode {
    // `mcp --as <actor>` is a word of the starter library, not of the window host: it ends in `mcp-disabled` (MCP is off).
    if args.first().map(String::as_str) == Some("mcp") {
        let words: Vec<std::ffi::OsString> = args.iter().map(std::ffi::OsString::from).collect();
        return shell::run_library(&words, &mut std::io::stdout().lock());
    }
    if args.first().map(String::as_str) == Some("--check-system") {
        return crate::check_system::run(registered, places, args);
    }
    if args.first().map(String::as_str) == Some("--list-commands") {
        return crate::list_commands::run(places, args);
    }
    let (args, new_window) = slots::strip(args);
    let by_word = frontend_by_word(&args, places);
    let args = &match with_installed(&args, places) {
        Ok(args) => package::with_standard_frontend(&args),
        Err(line) => {
            eprintln!("fs-starter: {line}");
            return ExitCode::from(Exit::FAILED.code());
        }
    };
    match fs_forms_run::parse(args) {
        Err(message) => {
            eprintln!("fs-starter: {message}\nTry `fs-starter --help`.");
            ExitCode::from(Exit::USAGE.code())
        }
        Ok(Command::Version) => {
            println!("{}", version_line());
            ExitCode::from(Exit::DONE.code())
        }
        Ok(Command::Help) => {
            println!("{HELP}{}", fs_forms_run::HELP);
            ExitCode::from(Exit::DONE.code())
        }
        // the list of blocks this build does not draw: the line of fs-forms-run itself (no copy here)
        Ok(Command::ListBlocks) => {
            ExitCode::from(Exit::of_frontend(fs_forms_run::run_code(args)).code())
        }
        Ok(Command::Check(c)) => {
            if let Err(code) = announce(&c, registered, places) {
                return code;
            }
            match Layouts::of_words(&c, places) {
                Ok(layouts) => crate::check_one::run(registered, places, &c, layouts.as_ref()),
                Err(code) => code,
            }
        }
        Ok(Command::Window(c)) => {
            let (program, link, modules) = match announce(&c, registered, places) {
                Ok(said) => said,
                Err(code) => return code,
            };
            // the person's choice of frontend (`fs.shell.frontend`) goes in before the layouts are read, unless a word named one
            let words;
            let (c, args) = match chosen_in(
                registered,
                places,
                &c,
                program.as_deref(),
                &link,
                (&args[..], by_word),
            )
            .and_then(|w| match fs_forms_run::parse(&w) {
                Ok(Command::Window(chosen)) => Some((chosen, w)),
                _ => None,
            }) {
                Some((chosen, w)) => {
                    words = w;
                    (chosen, &words[..])
                }
                None => (c, &args[..]),
            };
            // before anything is started: a frontend place that is refused ends here
            let layouts = match Layouts::of_words(&c, places) {
                Ok(layouts) => layouts,
                Err(code) => return code,
            };
            let frontends = layouts.as_ref().map_or(&[][..], Layouts::places);
            let sources = sources_of(registered, places, program.as_deref()).linked_by(link);
            let (sources, owners) = admitting(sources, modules, &c);
            if let Err(code) = plan_gate::run(&sources, &c, layouts.as_ref()) {
                return code;
            }
            // `--sample-data` is no window of the program: no place (no hand-over either way), no watched service, no mark (`own_window`)
            let own = own_window(&c);
            // held until the window is closed; a second start of the same program ends here (`HandedOver`)
            let (_place, slot) = match slots::single(
                program.as_deref().filter(|_| !c.sample_data),
                args,
                c.picture.is_some(),
                new_window,
            ) {
                Ok(place) => place,
                Err(code) => return code,
            };
            let sources = sources.slot(slot);
            let settings = settings_of(&sources, registered, own);
            // E3: the first reader of the settings. The value waits next to the start until `decide` (O4) takes it; without the service the
            // default `ask` holds and one line says so. A one-time `--picture` starts no service.
            if own && let Some(line) = program.as_deref().and_then(|p| settings.open_line(p)) {
                eprintln!("{line}");
            }
            // the look: word, then the program's setting, then the global one, then admin; the name goes to `fs-forms-run` as `--style`
            let looked =
                crate::look_apply::apply(settings, args, program.as_deref().filter(|_| own));
            let args = &looked;
            let layouts = layouts.as_ref();
            Layouts::say_no_frontend(layouts, &c);
            let sources = crate::settings_port::bind(sources, program.as_deref(), owners);
            let sources = if c.picture.is_some() {
                // `--picture` is a one-time command: a service it started itself is ended again
                sources.ending_what_it_started()
            } else {
                sources
            };
            let code = shell::around_window(
                registered.watch.as_ref(),
                places,
                program.as_deref().filter(|_| own),
                slot,
                &c.frontend,
                c.resumed,
                || fs_forms_run::run_code_in(args, &sources, frontends),
            );
            // not left to the drop of the records: the window may keep them alive
            sources.end_what_it_started();
            code
        }
        // `Command` grows (`#[non_exhaustive]`): a command this host has no code for is said, never ignored
        Ok(other) => not_built(&other),
    }
}

/// The sources of a window of `program`, over what the build registered.
fn sources_of(
    registered: &Registered,
    places: &SystemPlaces,
    program: Option<&str>,
) -> StarterSources {
    let sources = StarterSources::new(registered.modules.modules(places), Limits::default())
        .registered(registered);
    match program {
        Some(name) => sources.named(name),
        None => sources,
    }
}

/// A data package says which modules its window may connect to; any other description reaches one only (`admission.rs`). The settings
/// module is reached only by the installed settings program (A2/A6, `sources/settings.rs`). Also: the declared modules as owners of
/// settings, for the settings page.
fn admitting(
    sources: StarterSources,
    modules: Option<DeclaredModules>,
    c: &Config,
) -> (StarterSources, Vec<Owner>) {
    let owners = modules
        .as_ref()
        .map_or_else(Vec::new, DeclaredModules::setting_owners);
    let sources = match modules {
        Some(modules) => sources.declaring(modules),
        None => sources,
    };
    (
        sources.window_of_description(c.description.as_deref()),
        owners,
    )
}

/// The settings of this start: the registered ones, unless the program's link plan has no way to their service in this build (then
/// nothing is started for them, and one line says so).
fn settings_of<'a>(
    sources: &StarterSources,
    registered: &'a Registered,
    own: bool,
) -> &'a dyn SettingsStart {
    match sources.reaches(crate::open_setting::SOCKET_PROGRAM) {
        Ok(()) => registered.settings.as_ref(),
        Err(code) => {
            if own {
                eprintln!(
                    "fs-starter: yellow settings-not-started {}",
                    crate::sources::line(&code)
                );
            }
            &NoSettings
        }
    }
}

/// Whether the start itself names a frontend (`--frontend`): a word beats every choice.
fn frontend_by_word(args: &[String], places: &SystemPlaces) -> bool {
    let Ok(args) = with_installed(args, places) else {
        return false;
    };
    matches!(fs_forms_run::parse(&args), Ok(Command::Window(c)) if !c.frontend.is_empty())
}

/// The words of the start with the person's frontend in them, when there is a choice to apply (own window of a program, no word named
/// a frontend, the settings service reachable); the line of a refused choice is said here. `None` = the words stay.
fn chosen_in(
    registered: &Registered,
    places: &SystemPlaces,
    c: &Config,
    program: Option<&str>,
    link: &LinkPlan,
    (args, by_word): (&[String], bool),
) -> Option<Vec<String>> {
    let name = ProgramName::new(program.filter(|_| own_window(c))?).ok()?;
    let path = c.description.as_deref()?;
    let offered: Vec<String> = package::read(path)
        .ok()??
        .frontends
        .into_iter()
        .map(|f| f.id)
        .collect();
    let sources = sources_of(registered, places, program).linked_by(link.clone());
    sources.reaches(crate::open_setting::SOCKET_PROGRAM).ok()?;
    let stored = registered.settings.frontend(&name, &offered);
    let applied = FrontendChoice::of(stored).applied(by_word, &offered);
    if let Some(line) = applied.line() {
        eprintln!("{line}");
    }
    let words = applied.words(args);
    (applied != Applied::Keep).then_some(words)
}

/// The exit code of a command of `fs-forms-run` this host does not build: said on stderr (never silent), exit `Exit::USAGE`.
fn not_built(command: &impl std::fmt::Debug) -> ExitCode {
    eprintln!("{}", not_built_line(command));
    ExitCode::from(NOT_BUILT.code())
}

/// The exit code of a command this host does not build: the one of wrong words (the person asked for what this host cannot do).
const NOT_BUILT: Exit = Exit::USAGE;

/// The line that says it.
fn not_built_line(command: &impl std::fmt::Debug) -> String {
    format!(
        "fs-starter: command-not-built: {command:?} is not built in this host\nTry `fs-starter --help`."
    )
}

/// Say what the path is (a data package: its program, skeleton and layout) and which parts are pending. A package whose
/// `scaffold.toml` cannot be read ends here with the code of a failure, it is never opened as an empty window. Answers the
/// identity of a package ([`identity::of`]; `None`: another kind of description, which has no program of its own, or one that
/// only names an installed program), its link plan and the modules a package declares.
fn announce(
    c: &Config,
    registered: &Registered,
    places: &SystemPlaces,
) -> Result<(Option<String>, LinkPlan, Option<DeclaredModules>), ExitCode> {
    let mut program = None;
    let mut modules = None;
    let mut plan = LinkPlan::default();
    if let Some(path) = &c.description {
        match package::read(path) {
            Ok(Some(p)) => {
                eprintln!("{}", package::line(&p));
                plan = p.link.clone();
                modules = Some(p.modules.clone());
                match identity::of(path, &p.program, places) {
                    Ok(found) => program = found.name(),
                    Err(line) => {
                        eprintln!("fs-starter: {line}");
                        return Err(ExitCode::from(Exit::FAILED.code()));
                    }
                }
            }
            Ok(None) => {}
            Err(e) => {
                eprintln!("fs-starter: {e}");
                return Err(ExitCode::from(Exit::FAILED.code()));
            }
        }
    }
    eprintln!("{}", pending::note(registered.watch.note()));
    Ok((program, plan, modules))
}

/// Whether this window is one of the program itself: only then it holds the place of the single instance, the update hook watches the
/// module services and the mark of the run is written. A one-time `--picture` and a window of `--sample-data` (test data, nothing
/// real) are not.
fn own_window(c: &Config) -> bool {
    c.picture.is_none() && !c.sample_data
}

#[cfg(test)]
#[path = "host_tests.rs"]
mod tests;

//! Running a command line: the words are read by `fs-forms-run` (one reader, no second table of options); the host adds its own
//! name, version and help, the exit codes of the starter (`fs_starter::Exit`) and the line of the parts that are pending.
//!
//! Pattern: Adapter: the command of `fs-forms-run` in, an exit code of the starter out.

use std::process::ExitCode;
use std::sync::Arc;

use fs_forms_run::{Command, Config};
use fs_kernel_interfaces::object::LinkPlan;
use fs_starter::{Exit, SystemPlaces};

use crate::frontend_apply;
use crate::host_sources::{admitting, ending_if_picture, say_open_line, settings_of, sources_of};
use crate::identity;
use crate::layouts::Layouts;
use crate::modules_dir;
use crate::program_arg::with_installed;
use crate::registered::Registered;
use crate::slots;
use crate::sources::{DeclaredModules, DeclaredTypes};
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
fs-starter me [--modules DIR | --only-modules DIR] [--name NAME]\n\
    Sets up the one person of this installation (the first start): asks for your name (or takes --name NAME, which is still your own input), then yes or no, at a terminal, never a default. A window start of a program only says that the person is not set up yet.\n\
fs-starter --list-commands [--modules DIR | --only-modules DIR]\n\
    Lists the commands the host knows: the shared app.* and those of the bundled modules (id, module, version).\n\
    --modules DIR reads DIR as the bundled modules and the system modules folder as well; --only-modules DIR reads DIR INSTEAD of the system modules folder (no system module is read at all). The same two words work for --check-system and me.\n\
fs-starter --list-refusals [--modules DIR | --only-modules DIR]\n\
    Lists the module folders the host refused, with the causes (one line each); says so when none was refused.\n\
fs-starter --check-shipped\n\
    Checks the starter itself: matches the description this package installs (no path, no window). Exit 0 when it matches; the refusal is said on stderr.\n\
fs-starter (window start words above) [--modules DIR | --only-modules DIR]\n\
    The same two words on a window start (not with --sample-data, not with --check): the window host attaches the modules of DIR (with --only-modules, no system module), the forms, data and command labels come from them. A start with a folder says where the modules come from. A second start with a folder that would go to a window already open is refused (modules-dir-running-window, exit 2): that window keeps its modules; use --new-instance for one more window with the folder.\n\
fs-starter --check-system [--modules DIR | --only-modules DIR] [--program NAME]... [--description PATH]...\n\
    Checks what is installed and whether it runs: one line per finding, `ok|yellow|red code key=value`; exit 0 (ok, yellow) or 3 (red).\n\
    Starts each module service (and ends it again if it started it), asks its heartbeat, checks that MCP is off.\n\
    The words below are read by the window host (`fs-forms-run`), the one reader of them.\n";

/// The line `--version` prints.
#[must_use]
pub fn version_line() -> String {
    format!("fs-starter {}", env!("CARGO_PKG_VERSION"))
}

/// Run the words after the program name and return the exit code (0 done, 1 failed, 2 wrong words, 3 contract, 4 graphics).
#[must_use = "the exit code is the result of the program"]
pub fn run(registered: &Registered, args: &[String]) -> ExitCode {
    run_in(registered, &SystemPlaces::standard(), args)
}

/// [`run`] over the given system places (every read of a system place goes through this value).
pub(crate) fn run_in(registered: &Registered, places: &SystemPlaces, args: &[String]) -> ExitCode {
    if let Some(code) = host_command(registered, places, args) {
        return code;
    }
    let (args, new_window) = slots::strip(args);
    // the folder of modules of a window start (`--modules DIR`, `--only-modules DIR`): a word of the host, taken out before the words go on
    let (args, folder) = match modules_dir::take_folder(&args) {
        Ok(got) => got,
        Err(code) => return code,
    };
    let (args, named) = match with_installed(&args, places) {
        Ok(args) => (
            package::with_standard_frontend(&args),
            package::names_frontend(&args),
        ),
        Err(line) => {
            eprintln!("fs-starter: {line}");
            return ExitCode::from(Exit::FAILED.code());
        }
    };
    let args = &args;
    match fs_forms_run::parse(args) {
        Err(message) => {
            eprintln!("fs-starter: {message}\nTry `fs-starter --help`.");
            ExitCode::from(Exit::USAGE.code())
        }
        // the folder of modules belongs to a real window only: no other command, and no sample data (it attaches no module at all)
        Ok(ref command) if folder.is_some() && !modules_dir::takes_modules(command) => {
            modules_dir::refused()
        }
        Ok(Command::Version) => {
            println!("{}", version_line());
            ExitCode::from(Exit::DONE.code())
        }
        Ok(Command::Help) => help(),
        // the list of blocks this build does not draw: the line of fs-forms-run itself (no copy here)
        Ok(Command::ListBlocks) => {
            ExitCode::from(Exit::of_frontend(fs_forms_run::run_code(args)).code())
        }
        Ok(Command::Check(c)) => check_only(registered, places, &c),
        Ok(Command::Window(c)) => {
            let (program, link, modules, types) = match announce(&c, registered, places) {
                Ok(said) => said,
                Err(code) => return code,
            };
            // before anything is started: a frontend place that is refused ends here
            let layouts = match Layouts::of_words(&c, places) {
                Ok(layouts) => layouts,
                Err(code) => return code,
            };
            let frontends = layouts.as_ref().map_or(&[][..], Layouts::places);
            let sources =
                sources_of(registered, places, program.as_deref(), folder.as_ref()).linked_by(link);
            let (sources, owners) = admitting(sources, modules, types, &c);
            // the stored choice of a frontend (`fs.shell.frontend`), where no word names one
            let own = own_window(&c);
            let acting = program.as_deref().filter(|_| own);
            let (chosen, c) = frontend_apply::apply(args, named, c, &sources, registered, acting);
            let args = &chosen;
            if let Err(code) = plan_gate::run(&sources, &c, layouts.as_ref()) {
                return code;
            }
            // `--sample-data` is no window of the program: no place (no hand-over either way), no watched service, no mark (`own_window`)
            // held until the window is closed; a second start of the same program ends here (`HandedOver`)
            let (_place, slot) = match slots::single(
                program.as_deref().filter(|_| !c.sample_data),
                args,
                c.picture.is_some(),
                new_window,
                folder.is_some(),
            ) {
                Ok(place) => place,
                Err(code) => return code,
            };
            modules_dir::say_notice(folder.as_ref());
            let sources = sources.slot(slot);
            let settings = settings_of(&sources, registered, own);
            say_open_line(settings, acting);
            // the look: word, then the program's setting, then the global one, then admin; the name goes to `fs-forms-run` as `--style`
            let offered = frontend_apply::installed(&c);
            let looked = crate::look_apply::apply(settings, args, acting, &offered);
            let args = &looked;
            let layouts = layouts.as_ref();
            Layouts::say_no_frontend(layouts, &c);
            let sources = crate::settings_port::bind(sources, program.as_deref(), owners);
            let sources = Arc::new(ending_if_picture(sources, &c));
            // the first start of the person: only a real window of the person's own seat (`first_start::rule`); it never stops the window.
            // When the person is to be asked, the run shows the form `me` BEFORE the program window (forms builds the program later)
            let first = crate::first_start::first_act(registered.seat, &sources, &c);
            let code = shell::around_window(
                registered.watch.as_ref(),
                places,
                acting,
                slot,
                &c.frontend,
                c.resumed,
                // a graphics failure ends with words and its own exit code (`gpu`), every other panic as before
                || {
                    fs_starter_gpu::guarded(
                        c.picture.is_none(),
                        &fs_forms_run::session_locale(),
                        crate::notice::tell_refusal,
                        crate::notice::tell_failure,
                        || crate::window_run::open(args, &sources, frontends, first),
                    )
                },
            );
            // not left to the drop of the records: the window may keep them alive
            sources.end_what_it_started();
            code
        }
        // `Command` grows (`#[non_exhaustive]`): a command this host has no code for is said, never ignored
        Ok(other) => not_built(&other),
    }
}

/// The commands of the host itself, told by the first word (not about one program): `None` for any other words.
fn host_command(
    registered: &Registered,
    places: &SystemPlaces,
    args: &[String],
) -> Option<ExitCode> {
    // `mcp --as <actor>` is a word of the starter library, not of the window host: it ends in `mcp-disabled` (MCP is off).
    if args.first().map(String::as_str) == Some("mcp") {
        let words: Vec<std::ffi::OsString> = args.iter().map(std::ffi::OsString::from).collect();
        return Some(shell::run_library(&words, &mut std::io::stdout().lock()));
    }
    if args.first().map(String::as_str) == Some(crate::first_start::names::ME_WORD) {
        return Some(crate::first_start::run_me_command(registered, places, args));
    }
    if args.first().map(String::as_str) == Some("--check-system") {
        return Some(crate::check_system::run(registered, places, args));
    }
    if args.first().map(String::as_str) == Some(crate::check_shipped::WORD) {
        return Some(crate::check_shipped::run(registered, places, args));
    }
    if args.first().map(String::as_str) == Some("--list-commands") {
        return Some(crate::list_commands::run(places, args));
    }
    if args.first().map(String::as_str) == Some(crate::list_refusals::WORD) {
        return Some(crate::list_refusals::run(places, args));
    }
    None
}

/// `--check`: say what the description is and which parts are pending, then match it against the places.
pub(crate) fn check_only(registered: &Registered, places: &SystemPlaces, c: &Config) -> ExitCode {
    if let Err(code) = announce(c, registered, places) {
        return code;
    }
    match Layouts::of_words(c, places) {
        Ok(layouts) => crate::check_one::run(registered, places, c, layouts.as_ref()),
        Err(code) => code,
    }
}

/// `--help`: the words of the host, then those of the window host.
fn help() -> ExitCode {
    println!("{HELP}{}", fs_forms_run::HELP);
    ExitCode::from(Exit::DONE.code())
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

/// What a package says about itself: its program name, link plan, declared modules and the types they own.
type Announced = (
    Option<String>,
    LinkPlan,
    Option<DeclaredModules>,
    DeclaredTypes,
);

/// Say what the path is (a data package: its program, skeleton and layout) and which parts are pending. A package whose
/// `scaffold.toml` cannot be read ends here with the code of a failure, it is never opened as an empty window. Answers the
/// identity of a package ([`identity::of`]; `None`: another kind of description, which has no program of its own, or one that
/// only names an installed program), its link plan, the modules a package declares and the types they own.
fn announce(
    c: &Config,
    registered: &Registered,
    places: &SystemPlaces,
) -> Result<Announced, ExitCode> {
    let mut program = None;
    let mut modules = None;
    let mut types = DeclaredTypes::default();
    let mut plan = LinkPlan::default();
    if let Some(path) = &c.description {
        match package::read(path) {
            Ok(Some(p)) => {
                eprintln!("{}", package::line(&p));
                plan = p.link.clone();
                modules = Some(p.modules.clone());
                types = p.types.clone();
                match identity::of(path, &p.program, places) {
                    Ok(found) => {
                        found.tell_window(|attested| registered.tell_window(attested));
                        program = found.name();
                    }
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
    Ok((program, plan, modules, types))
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

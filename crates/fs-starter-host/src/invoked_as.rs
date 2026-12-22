//! The name the host was called by: a program package installs `fs-<name>` as a link to `fs-starter`, and that call means
//! `fs-starter --program <name>`.
//!
//! Pattern: Adapter (the busybox "multi-call binary": `argv[0]` in, the words of `--program` out; the place check stays `SystemPlaces`).

use std::ffi::OsStr;
use std::path::Path;
use std::process::ExitCode;

use fs_starter::{Exit, ProgramName, SystemPlaces};

use crate::registered::Registered;

/// The commands of the host itself, told by the first word: they are not about one program, so the name adds nothing to them.
const HOST_COMMANDS: [&str; 6] = [
    "mcp",
    crate::check_shipped::WORD,
    "--check-system",
    "--list-commands",
    crate::list_refusals::WORD,
    crate::first_start::names::ME_WORD,
];

/// Run the words of a start together with the name it was called by (`argv[0]`), see [`words`], over what the composition root
/// registered.
#[must_use = "the exit code is the result of the program"]
pub fn run_as(registered: &Registered, called: &OsStr, args: &[String]) -> ExitCode {
    run_as_in(registered, &SystemPlaces::standard(), called, args)
}

/// [`run_as`] over the given places; only the feature `test-support` can make others than the standard ones (the test host).
#[must_use = "the exit code is the result of the program"]
pub fn run_as_in(
    registered: &Registered,
    places: &SystemPlaces,
    called: &OsStr,
    args: &[String],
) -> ExitCode {
    match words(called, args, places) {
        Ok(args) => crate::host::run_in(registered, places, &args),
        Err(line) => {
            eprintln!("fs-starter: {line}\nTry `fs-starter --help`.");
            ExitCode::from(Exit::USAGE.code())
        }
    }
}

/// The program a call name stands for: the last part of `argv[0]` (on Windows without `.exe`) is `fs-<name>` with a `<name>` that is
/// a program name. `fs-starter` is the host itself. Only the NAME is taken from `argv[0]`, never its folder.
fn program_of(called: &OsStr) -> Option<ProgramName> {
    let file = Path::new(called).file_name()?.to_str()?;
    let name = without_exe(file).strip_prefix("fs-")?;
    ProgramName::parse(name).filter(|n| n.as_str() != "starter")
}

/// `file` without the ending of program files of this system (empty on Unix; Windows does not care about its case).
fn without_exe(file: &str) -> &str {
    let suffix = std::env::consts::EXE_SUFFIX;
    match file.len().checked_sub(suffix.len()) {
        Some(at) if file.is_char_boundary(at) && file[at..].eq_ignore_ascii_case(suffix) => {
            &file[..at]
        }
        _ => file,
    }
}

/// The words the host runs: `--program <name>` is put in front when the call name stands for a program that is there in the system
/// place of the data packages. Everything else stays as it is: another name, a name with no package, a command of the host
/// ([`HOST_COMMANDS`]), a `--program` that already names the same program. A package that is there but does not pass the system
/// check is named too, so that `--program` refuses it with its reason.
///
/// # Errors
/// `program-name-conflict` when a `--program` names another program than the call name: the command `fs-tasks` never opens
/// something else, and no word is silently dropped.
fn words(called: &OsStr, args: &[String], places: &SystemPlaces) -> Result<Vec<String>, String> {
    let unchanged = || Ok(args.to_vec());
    let Some(name) = program_of(called) else {
        return unchanged();
    };
    let name = name.as_str();
    if args
        .first()
        .is_some_and(|a| HOST_COMMANDS.contains(&a.as_str()))
    {
        return unchanged();
    }
    // presence, not the check: a place that does not pass would refuse every name, also one without a package
    if !places.has_program(name) {
        return unchanged();
    }
    let mut named = false;
    for (at, _) in args.iter().enumerate().filter(|(_, a)| *a == "--program") {
        named = true;
        if let Some(other) = args.get(at + 1).filter(|v| *v != name) {
            return Err(format!(
                "program-name-conflict: called as fs-{name}, but --program names {other:?}"
            ));
        }
    }
    if named {
        return unchanged();
    }
    let mut out = vec!["--program".to_owned(), name.to_owned()];
    out.extend_from_slice(args);
    Ok(out)
}

#[cfg(test)]
#[path = "invoked_as_tests.rs"]
mod tests;

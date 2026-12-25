//! `--list-commands [--modules DIR | --only-modules DIR]`: the commands the host knows, one line each.
//!
//! Pattern: Adapter (the registry in, lines and an exit code of the starter out).

use std::path::PathBuf;
use std::process::ExitCode;

use fs_starter::{Exit, SystemPlaces};

use crate::modules_dir::ModulesDir;

/// `--list-commands [--modules DIR | --only-modules DIR]`: the registry (`app.*` plus the bundled modules' sets) as lines, one per command. The folder
/// of the bundled modules is `--modules DIR` (the system folder is read too) or `--only-modules DIR` (the system folder is not read), else `modules/` next to the binary. A set that is refused is said on stderr and left
/// out; the exit code is then 1.
pub(crate) fn run(places: &SystemPlaces, args: &[String]) -> ExitCode {
    // Only the default folder next to the binary may be missing; a folder that was named must be there (never silent).
    let system = places.modules();
    let chosen = match args {
        [_, flag, dir] => ModulesDir::of(flag, dir),
        _ => None,
    };
    let (dir, named, system): (Option<PathBuf>, bool, Option<PathBuf>) = match (args, chosen) {
        // no folder next to the binary is `None` (no empty path stands for it); where it is the system folder too (Windows install) it
        // is read once, as a package
        ([_], _) => (
            fs_kernel_trusted_path::bundled_modules_dir().filter(|b| {
                !system
                    .as_deref()
                    .is_some_and(|s| crate::registry::is_same_folder(b, s))
            }),
            false,
            system,
        ),
        (_, Some(named)) => {
            let f = named.folders(system.as_deref());
            (Some(f.bundled), true, f.system)
        }
        _ => {
            eprintln!(
                "fs-starter: --list-commands takes only --modules DIR or --only-modules DIR\nTry `fs-starter --help`."
            );
            return ExitCode::from(Exit::USAGE.code());
        }
    };
    let mut registry = crate::registry::Registry::new();
    let mut refused = match dir.as_deref().map(|d| registry.load_bundled(d)) {
        None => Vec::new(),
        Some(Ok(refused)) => refused,
        Some(Err(e)) if !named && e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Some(Err(e)) => {
            eprintln!(
                "fs-starter: modules folder {:?}: {e}",
                dir.unwrap_or_default().to_string_lossy()
            );
            return ExitCode::from(Exit::FAILED.code());
        }
    };
    // The modules of the package manager (system folder): only what `SystemPackaged` accepts; a missing folder is fine.
    let more = system
        .as_deref()
        .map(|s| registry.load_packages(s, &crate::registry::SystemPackaged::in_places(places)));
    match more {
        None => {}
        Some(Ok(more)) => refused.extend(more),
        Some(Err(e)) if e.kind() == std::io::ErrorKind::NotFound => {}
        Some(Err(e)) => {
            eprintln!("fs-starter: system modules folder: {e}");
            return ExitCode::from(Exit::FAILED.code());
        }
    }
    for line in registry.lines() {
        println!("{line}");
    }
    for (module, why) in &refused {
        for r in why {
            eprintln!("fs-starter: module {module:?}: {r}");
        }
    }
    ExitCode::from(
        if refused.is_empty() {
            Exit::DONE
        } else {
            Exit::FAILED
        }
        .code(),
    )
}

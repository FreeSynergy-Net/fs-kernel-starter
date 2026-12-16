//! The parts a window of a program is built from in `host.rs`: its sources over what the build registered, the modules and types its
//! package declares, and the settings this start asks.
//!
//! Pattern: Factory (builds the sources and the settings object of one start).

use fs_forms_run::Config;
use fs_settings::Owner;

use crate::modules_dir::ModulesDir;
use crate::registered::{NoSettings, Registered, SettingsStart};
use crate::sources::{DeclaredModules, DeclaredTypes, Limits, Modules, StarterSources};
use fs_starter::SystemPlaces;

/// The sources of a window of `program`: over what the build registered, or, when the person named a folder of modules
/// (`--modules DIR`, `--only-modules DIR`), over the modules of that folder read the way `--check-system` reads them
/// ([`Modules::in_folders`]); the registered modules of the build are then not used.
pub(crate) fn sources_of(
    registered: &Registered,
    places: &SystemPlaces,
    program: Option<&str>,
    named: Option<&ModulesDir>,
) -> StarterSources {
    let modules = match named {
        Some(named) => Modules::in_folders(places, &named.folders(places.modules().as_deref())),
        None => registered.modules.modules(places),
    };
    let sources = StarterSources::new(modules, Limits::default()).registered(registered);
    match program {
        Some(name) => sources.named(name),
        None => sources,
    }
}

/// A data package says which modules its window may connect to; any other description reaches one only (`admission.rs`). The settings
/// module is reached only by the installed settings program (A2/A6, `sources/settings.rs`). Also: the declared modules as owners of
/// settings, for the settings page.
pub(crate) fn admitting(
    sources: StarterSources,
    modules: Option<DeclaredModules>,
    types: DeclaredTypes,
    c: &Config,
) -> (StarterSources, Vec<Owner>) {
    let owners = modules
        .as_ref()
        .map_or_else(Vec::new, DeclaredModules::setting_owners);
    let sources = match modules {
        Some(modules) => sources.declaring(modules),
        None => sources,
    }
    .typed(types);
    (
        sources.window_of_description(c.description.as_deref()),
        owners,
    )
}

/// The settings of this start: the registered ones, unless the program's link plan has no way to their service in this build (then
/// nothing is started for them, and one line says so).
pub(crate) fn settings_of<'a>(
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

/// E3: the first reader of the settings. The value waits next to the start until `decide` (O4) takes it; without the service the default
/// `ask` holds and one line says so. Only a window of the program itself (`program` is `Some`) asks; a one-time `--picture` starts no service.
pub(crate) fn say_open_line(settings: &dyn SettingsStart, program: Option<&str>) {
    if let Some(line) = program.and_then(|p| settings.open_line(p)) {
        eprintln!("{line}");
    }
}

/// `--picture` is a one-time command: a service it started itself is ended again.
pub(crate) fn ending_if_picture(sources: StarterSources, c: &Config) -> StarterSources {
    if c.picture.is_some() {
        sources.ending_what_it_started()
    } else {
        sources
    }
}

#[cfg(test)]
#[path = "host_sources_tests.rs"]
mod tests;

//! The look settings out of opened settings: which layer said what. The layers of fs-settings already put the program over the
//! person over the default (`resolve`); here the layer of each value is only sorted into "program" and "global" for [`crate::look::Wanted`].
//! No service: nothing is read, one visible line says so (the default look holds), never a crash.
//!
//! Pattern: Adapter (`Settings` of fs-settings in, [`Wanted`] out) + Null object (no service: no layers).

use std::path::Path;

use fs_components_styles::StyleName;
use fs_components_styles::theme_registry::ThemeRegistry;
use fs_rpc::SingleTimes;
use fs_settings::{
    Catalog, Coded, Declares, FRONTEND, Layer as Level, ProgramName, STYLE, SettingCode, Settings,
    ShellSettings, Value, person_choice,
};
use fs_starter::{
    COLOR_SCHEME, ICON_SET, RESOURCE_DEFAULT, StarterSettings, THEME, THEME_FALLBACK,
    scaffold_catalog,
};

use crate::look::{Layer, Locked, Wanted};
use crate::look_registry::ResourceChoices;
use crate::open_setting::{open_settings, system_bin};

/// The styles the shell offers: every name of `StyleName::all` over the registry, and the default style even where the registry has
/// none (an empty list, or one without the default, would refuse the whole catalog).
#[must_use]
pub fn shell_styles(registry: &dyn ThemeRegistry) -> Vec<String> {
    let mut all: Vec<String> = StyleName::all(registry)
        .iter()
        .map(ToString::to_string)
        .collect();
    if !all.iter().any(|s| s == THEME_FALLBACK) {
        all.push(THEME_FALLBACK.to_owned());
    }
    all
}

/// The catalog of the scaffold with the look settings: the file `catalog/settings.toml` (lists filled from the registry) and the
/// declarations of the shell (`fs.look.style`, `fs.shell.*`) with the installed styles. The frontend choice offers no frontend here (see
/// [`catalog_with_frontends`]).
///
/// # Errors
/// `catalog-invalid` or `default-invalid` (never for the declarations of this crate; a test proves it).
pub fn catalog_with_look(registry: &dyn ThemeRegistry) -> Result<Catalog, Coded<SettingCode>> {
    catalog_with_frontends(registry, &[])
}

/// [`catalog_with_look`] with the frontends a package offers (`fs.shell.frontend` lists them; the first is the default).
///
/// # Errors
/// As [`catalog_with_look`].
pub fn catalog_with_frontends(
    registry: &dyn ThemeRegistry,
    frontends: &[String],
) -> Result<Catalog, Coded<SettingCode>> {
    let mut all = scaffold_catalog(&ResourceChoices(registry))?.declarations()?;
    let shell = ShellSettings::new(
        shell_styles(registry),
        THEME_FALLBACK.to_owned(),
        frontends.to_vec(),
        frontends
            .first()
            .map_or_else(|| RESOURCE_DEFAULT.to_owned(), Clone::clone),
    );
    all.extend(shell.declarations()?);
    Catalog::of(all)
}

/// One key: where its effective value came from, and the word. `Default` (nobody set it) is `None`.
fn value_of(settings: &Settings, which: (&str, &str)) -> (Option<String>, Option<String>) {
    let Some(e) = StarterSettings::key(which)
        .ok()
        .and_then(|k| settings.get(&k))
    else {
        return (None, None);
    };
    let Value::Choice(word) = e.value else {
        return (None, None);
    };
    match e.from {
        Level::Program | Level::NamedProgram => (Some(word), None),
        Level::Default => (None, None),
        _ => (None, Some(word)),
    }
}

/// The frontend the person chose for `program` among the `offered` ids (`fs.shell.frontend`; a choice only, never the default), or
/// `None` (no service, nothing offered, nothing chosen).
#[must_use]
pub fn chosen_frontend(
    program: &ProgramName,
    offered: &[String],
    socket: &Path,
    running: &Path,
    registry: &dyn ThemeRegistry,
) -> Option<String> {
    if offered.is_empty() {
        return None;
    }
    let settings = catalog_with_frontends(registry, offered)
        .and_then(|c| {
            open_settings(
                program,
                c,
                socket,
                running,
                system_bin(),
                &SingleTimes::default(),
            )
        })
        .ok()?;
    let key = StarterSettings::key(FRONTEND).ok()?;
    person_choice(&settings.get(&key)?)
}

/// The program and global layers of the look settings in `settings`.
#[must_use]
pub fn read_layers(settings: &Settings) -> (Layer, Layer) {
    let mut program = Layer::default();
    let mut global = Layer::default();
    // the style of the shell (what the settings change); a value of the older key `fs.look.theme` still holds below it
    let (p, g) = value_of(settings, STYLE);
    let (old_p, old_g) = value_of(settings, THEME);
    (program.theme, global.theme) = (p.or(old_p), g.or(old_g));
    let (p, g) = value_of(settings, COLOR_SCHEME);
    (program.scheme, global.scheme) = (p, g);
    let (p, g) = value_of(settings, ICON_SET);
    (program.icon_set, global.icon_set) = (p, g);
    (program, global)
}

/// What the window asks for: the word, and the settings of `program` over the service on `socket`. Without the service the layers are
/// empty and the second value says why (the line to show).
#[must_use]
pub fn wanted_for(
    word: Option<String>,
    program: &ProgramName,
    socket: &Path,
    running: &Path,
    registry: &dyn ThemeRegistry,
) -> (Wanted, Option<String>) {
    let opened = catalog_with_look(registry).and_then(|c| {
        open_settings(
            program,
            c,
            socket,
            running,
            system_bin(),
            &SingleTimes::default(),
        )
    });
    match opened {
        Ok(settings) => {
            let (program, global) = read_layers(&settings);
            (
                Wanted {
                    word,
                    program,
                    global,
                    locked: read_lock(&settings),
                },
                None,
            )
        }
        Err(why) => (
            Wanted {
                word,
                ..Wanted::default()
            },
            Some(format!(
                "fs-starter: yellow look-unavailable {} (the default look holds)",
                why.erase()
            )),
        ),
    }
}

/// The theme the administrator locked (the lock of `fs.look.style`, else of `fs.look.theme`, in the instance layer), with who and why.
#[must_use]
pub fn read_lock(settings: &Settings) -> Option<Locked> {
    [STYLE, THEME].into_iter().find_map(|which| {
        let e = StarterSettings::key(which)
            .ok()
            .and_then(|k| settings.get(&k))?;
        let lock = e.lock?;
        match e.value {
            Value::Choice(theme) => Some(Locked {
                theme,
                reason: lock.reason,
                by: lock.locked_by,
            }),
            _ => None,
        }
    })
}

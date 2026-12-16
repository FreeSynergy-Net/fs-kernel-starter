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
    Catalog, Coded, Declares, Layer as Level, ProgramName, STYLE, SettingCode, Settings,
    ShellSettings, Value,
};
use fs_starter::{
    COLOR_SCHEME, ICON_SET, RESOURCE_DEFAULT, StarterSettings, THEME, THEME_FALLBACK,
    scaffold_catalog,
};

use crate::look::{Layer, Locked, Wanted};
use crate::look_registry::ResourceChoices;
use crate::open_setting::{open_store, system_bin};
use crate::own_keys::OwnKeys;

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
/// declarations of the shell (`fs.look.style`, `fs.shell.*`) with the installed styles. The offer list of the frontend choice
/// is the one the caller passes (empty here).
///
/// # Errors
/// `catalog-invalid` or `default-invalid` (never for the declarations of this crate; a test proves it).
pub fn catalog_with_look(registry: &dyn ThemeRegistry) -> Result<Catalog, Coded<SettingCode>> {
    catalog_with_frontends(registry, &[])
}

/// [`catalog_with_look`] with the installed `frontends` of one program as the offer list of `fs.shell.frontend` (the first is its default).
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
    wanted_among(word, program, &[], socket, running, registry)
}

/// [`wanted_for`] with the `frontends` of the program's package as the offer list of `fs.shell.frontend`.
#[must_use]
pub fn wanted_among(
    word: Option<String>,
    program: &ProgramName,
    frontends: &[String],
    socket: &Path,
    running: &Path,
    registry: &dyn ThemeRegistry,
) -> (Wanted, Option<String>) {
    let opened = catalog_with_frontends(registry, frontends).and_then(|c| {
        let store = open_store(
            program,
            socket,
            running,
            system_bin(),
            &SingleTimes::default(),
        )?;
        Ok((c, store))
    });
    match opened {
        Ok((catalog, store)) => {
            let got = OwnKeys::of_service(store, socket, program.clone()).look(catalog);
            (
                Wanted {
                    word,
                    program: got.program,
                    global: got.global,
                    locked: got.locked,
                },
                got.unread,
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

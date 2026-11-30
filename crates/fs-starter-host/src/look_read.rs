//! The look settings out of opened settings: which layer said what. The layers of fs-settings already put the program over the
//! person over the default (`resolve`); here the layer of each value is only sorted into "program" and "global" for [`crate::look::Wanted`].
//! No service: nothing is read, one visible line says so (the default look holds), never a crash.
//!
//! Pattern: Adapter (`Settings` of fs-settings in, [`Wanted`] out) + Null object (no service: no layers).

use std::path::Path;

use fs_components_styles::theme_registry::ThemeRegistry;
use fs_rpc::SingleTimes;
use fs_settings::{
    Catalog, CatalogFile, Coded, Layer as Level, ProgramName, SettingCode, Settings, Value,
};
use fs_starter::{COLOR_SCHEME, ICON_SET, StarterSettings, THEME, scaffold_catalog};

use crate::look::{Layer, Locked, Wanted};
use crate::look_registry::ResourceChoices;
use crate::open_setting::{open_settings, system_bin};

/// The catalog of the scaffold with the look settings: the file `catalog/settings.toml`, the lists of names filled from the registry (one list, no copy in the code).
///
/// # Errors
/// `catalog-invalid` or `default-invalid` (never for the declarations of this crate; a test proves it).
pub fn catalog_with_look(registry: &dyn ThemeRegistry) -> Result<Catalog, Coded<SettingCode>> {
    CatalogFile::gather(&[&scaffold_catalog(&ResourceChoices(registry))?])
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
    let (p, g) = value_of(settings, THEME);
    (program.theme, global.theme) = (p, g);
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

/// The theme the administrator locked (the lock of `fs.look.theme` in the instance layer of fs-settings), with who and why.
#[must_use]
pub fn read_lock(settings: &Settings) -> Option<Locked> {
    let e = StarterSettings::key(THEME)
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
}

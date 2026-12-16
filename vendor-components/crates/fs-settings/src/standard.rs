//! The settings every program has through its shell: language, style, light/dark (the first use: switch them LIVE in
//! every program), and the first day of the week, and the frontend choice (a default the person changes, not a fixed state; b7 to fs-starter O11).
//! More (contrast, font, motion, sound; ADR 0074, ADR 0097 decision 2 "Darstellung") follow as further declarations of
//! their own blocks, not here (draft §9).
//!
//! The settings are data (`catalog/settings.toml`); only `fs.time.zone` is still written here.
//!
//! Pattern: Strategy ([`Declares`], [`ChoiceSource`]) with the lists passed in: the shell knows which styles are installed
//! (fs-components-styles `StyleName::all` over its `ThemeRegistry`), this crate does not.

use std::collections::BTreeMap;

use fs_components_words::WEEK_START_CHOICES;
use fs_types::coded::Coded;
use fs_types::{BasicValue, TimeZoneName};

use crate::catalog_file::CatalogFile;
use crate::choice_source::ChoiceSource;
use crate::codes::{SettingCode, keys};
use crate::declare::{Declaration, Declares};
use crate::declared_kind::DeclaredKind;
use crate::layer::Layer;
use crate::names::{GroupId, Owner, OwnerKind, SettingKey};
use crate::resolve::Effective;
use crate::setting_kinds::ListedKind;
use crate::value::{Kind, Value};

/// `fs.shell.language`: the language of the program's words (BCP 47). Default `en` (end of the ADR 0057 chain); the
/// system layer brings the desktop language.
pub const LANGUAGE: (&str, &str) = ("shell", "language");
/// `fs.time.zone`: the time zone of the person (IANA name, `Europe/Berlin`, checked by fs-types `TimeZoneName`). Block default
/// `UTC` (the "nothing known" end of the chain); the system layer is meant to bring the zone of the machine (not built yet: no `SystemSource` brings it, so it is `UTC` until the person chooses; no module reads the setting today), the person changes it.
/// Modules are meant to read it through the settings service; none keeps its own.
pub const ZONE: (&str, &str) = ("time", "zone");
/// `fs.look.style`: the style (theme) id.
pub const STYLE: (&str, &str) = ("look", "style");
/// `fs.look.scheme`: `light` or `dark`. No profile value = follow the system (portal `color-scheme`).
pub const SCHEME: (&str, &str) = ("look", "scheme");
/// `fs.look.compact`: denser spacing, yes or no (read by the scale of `fs-components-render`). Default off.
pub const COMPACT: (&str, &str) = ("look", "compact");
/// `fs.look.zoom`: percent, 50 to 300, default 100 (read by the scale of `fs-components-render`).
pub const ZOOM: (&str, &str) = ("look", "zoom");
/// `fs.look.font`: a choice word: `style` (the style's own fonts, the default) or a family word the reader of `fs-components-render` knows (`data/fonts.toml`).
pub const FONT: (&str, &str) = ("look", "font");

/// `fs.shell.frontend`: the frontend the program opens. The block default is the program's `fs:default`, else its
/// standard frontend (ADR 0094 4(b)). The starter takes the person's choice only (layer person/program, or a lock) and
/// keeps its own order: word > choice of the person > `fs:default` > standard frontend (fs-starter `pick`).
pub const FRONTEND: (&str, &str) = ("shell", "frontend");

/// `fs.shell.refresh-ms`: how often the shell asks for changes while a window is open (b7 decision O7: adjustable;
/// see [`crate::Pace`]). Milliseconds, 250 to 60000, default 1000.
pub const REFRESH: (&str, &str) = ("shell", "refresh-ms");

/// `fs.shell.week-start`: the first day of the week, `auto` (CLDR of the region) or `mon` … `sun`. The host hangs it on the locale as
/// `-u-fw-<day>` (`fs_components_words::with_week_start`) before it asks for the date names. Default `auto`.
pub const WEEK_START: (&str, &str) = ("shell", "week-start");

/// The settings of the shell that are data (`catalog/settings.toml`).
const DATA: &str = include_str!("../catalog/settings.toml");

/// One source the shell's data file names (`enum-from`): its names and, where the program has one, its own default.
#[derive(Clone, Debug)]
struct Source {
    names: Vec<String>,
    /// Replaces the default written in the file.
    own_default: Option<String>,
}

impl Source {
    /// Gives `d` its default and its choices: the names as they are, the default first where they do not have it (an
    /// empty or outdated list never refuses the catalog, see [`ChoiceSource::choices`]).
    fn fill(&self, d: &mut Declaration) {
        if let Some(own) = &self.own_default {
            d.default = Value::Choice(own.clone());
        }
        let mut keys = self.names.clone();
        if let Value::Choice(default) = &d.default
            && !keys.contains(default)
        {
            keys.insert(0, default.clone());
        }
        d.kind = DeclaredKind::of(ListedKind { keys });
    }
}

/// The shell's declarations.
#[derive(Clone, Debug)]
pub struct ShellSettings {
    sources: BTreeMap<&'static str, Source>,
}

impl ShellSettings {
    /// With the installed `styles` (ids) and the frontend's own default style (ADR 0074 line 98: a frontend names its
    /// standard look), the installed `frontends` (ids) and `default_frontend` (`fs:default`, else the standard one).
    /// A default that is not in its list is offered all the same.
    #[must_use]
    pub fn new(
        styles: Vec<String>,
        default_style: String,
        frontends: Vec<String>,
        default_frontend: String,
    ) -> Self {
        let installed = |names, own| Source {
            names,
            own_default: Some(own),
        };
        let days = Source {
            names: WEEK_START_CHOICES.iter().map(|k| (*k).to_owned()).collect(),
            own_default: None,
        };
        Self {
            sources: BTreeMap::from([
                ("installed:style", installed(styles, default_style)),
                ("installed:frontend", installed(frontends, default_frontend)),
                ("words:week-start", days),
            ]),
        }
    }

    /// The key of one of the constants above.
    ///
    /// # Errors
    /// `key-invalid` (never for the constants; a K-test proves it).
    pub fn key(which: (&str, &str)) -> Result<SettingKey, Coded<SettingCode>> {
        SettingKey::new(&Owner::new(OwnerKind::Framework, which.0)?, which.1)
    }

    /// The data file with what only the running program knows. Unlike [`CatalogFile::fill`] the list is the source's,
    /// in its order: the default of the file is no installed name.
    fn data(&self) -> Result<Vec<Declaration>, Coded<SettingCode>> {
        let mut file = CatalogFile::parse(DATA, "fs-settings")?;
        for (key, from) in std::mem::take(&mut file.open) {
            let source = self.sources.get(from.as_str());
            let source = source.ok_or_else(|| not_declared(&key))?;
            let d = file.list.iter_mut().find(|d| d.key == key);
            source.fill(d.ok_or_else(|| not_declared(&key))?);
        }
        Ok(file.list)
    }
}

fn not_declared(key: &SettingKey) -> Coded<SettingCode> {
    Coded::new(SettingCode::NotDeclared).with_text(keys::KEY, key.as_str())
}

/// The sources the shell's data file names.
impl ChoiceSource for ShellSettings {
    fn choices(&self, from: &str) -> Option<Vec<String>> {
        self.sources.get(from).map(|s| s.names.clone())
    }
}

impl Declares for ShellSettings {
    fn declarations(&self) -> Result<Vec<Declaration>, Coded<SettingCode>> {
        let utc = TimeZoneName::parse("UTC").map_err(|_| {
            Coded::new(SettingCode::DefaultInvalid).with_text(keys::KEY, "fs.time.zone")
        })?;
        let mut data = self.data()?;
        // the order of the settings page
        let mut take = |which| {
            let key = Self::key(which)?;
            let at = data.iter().position(|d| d.key == key);
            at.map(|at| data.remove(at))
                .ok_or_else(|| not_declared(&key))
        };
        Ok(vec![
            take(LANGUAGE)?,
            take(STYLE)?,
            take(SCHEME)?,
            take(COMPACT)?,
            take(ZOOM)?,
            take(FONT)?,
            take(FRONTEND)?,
            take(REFRESH)?,
            take(WEEK_START)?,
            Declaration::new(
                Self::key(ZONE)?,
                Kind::Zone,
                Value::Zone(utc),
                GroupId::new("time")?,
            ),
        ])
    }
}

/// The person's frontend choice for fs-starter's `Preference`: `Some(id)` only when the person chose (program or general
/// profile) or a lock holds it; `None` lets the starter go on with `fs:default` and the standard frontend.
#[must_use]
pub fn person_choice(e: &Effective) -> Option<String> {
    let chosen = e.from >= Layer::Person || e.lock.is_some();
    match (&e.value, chosen) {
        (Value::Choice(id), true) => Some(id.clone()),
        _ => None,
    }
}

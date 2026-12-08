//! The look of a window from the word and the settings: theme (style), light/dark and icon set. The order of the theme is
//! the word `--style NAME`, then the setting of the program, then the global setting, then `admin`. A name the registry does not
//! have is never guessed: the next step of the order holds and ONE visible line says which name and where (`yellow look-unknown`).
//!
//! The lists of names come from a [`ThemeRegistry`] (no fixed list here). A theme is only CSS; its text is read later by the
//! reader of C4, this module decides only WHICH name.
//!
//! Pattern: Chain of Responsibility (the steps of the order, the first one with a known name decides) over the registry
//! (Adapter: `ThemeRegistry` in, a name out).

use fs_components_styles::theme_registry::{ThemeKind, ThemeRegistry};
use fs_starter::{ICON_SET_OWN, SCHEME_DARK, SCHEME_LIGHT, SCHEME_SYSTEM, THEME_FALLBACK};

/// A step of the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The lock of the administrator (`fs.look.theme` locked in the instance layer): above the word.
    Locked,
    /// The word `--style NAME` of this start.
    Word,
    /// The setting of this program.
    Program,
    /// The global setting (the person's, for all programs).
    Global,
    /// Nothing else held: the built-in default.
    Fallback,
}

impl Stage {
    /// The token in the lines.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Locked => "locked",
            Self::Word => "word",
            Self::Program => "program",
            Self::Global => "global",
            Self::Fallback => "fallback",
        }
    }
}

/// What one layer of the settings says (`None`: nothing set there).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layer {
    /// `fs.look.theme`.
    pub theme: Option<String>,
    /// `fs.look.color-scheme`.
    pub scheme: Option<String>,
    /// `fs.look.icon-set`.
    pub icon_set: Option<String>,
}

/// Everything that is asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wanted {
    /// The theme the administrator locked, if one did.
    pub locked: Option<Locked>,
    /// The word `--style NAME`.
    pub word: Option<String>,
    /// The settings of the program.
    pub program: Layer,
    /// The global settings.
    pub global: Layer,
}

/// What the window gets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    /// The theme (style) name.
    pub theme: String,
    /// Which step of the order decided the theme.
    pub theme_from: Stage,
    /// `system`, `light` or `dark`.
    pub scheme: String,
    /// The icon set name, or `style` (the one of the theme).
    pub icon_set: String,
    /// The lines of names that were refused (`yellow look-unknown ...`), in the order they were met.
    pub notices: Vec<String>,
}

impl Look {
    /// The state line (stderr).
    #[must_use]
    pub fn line(&self) -> String {
        format!(
            "fs-starter: ok look theme={} from={} color-scheme={} icon-set={}",
            self.theme,
            self.theme_from.as_str(),
            self.scheme,
            self.icon_set
        )
    }
}

/// The first step with a name that is in `known`; each refused name adds a line to `notices`.
fn first_known(
    kind: &str,
    steps: &[(Stage, Option<&str>)],
    known: &[String],
    notices: &mut Vec<String>,
) -> Option<(Stage, String)> {
    for &(stage, name) in steps {
        let Some(name) = name else { continue };
        if known.iter().any(|k| k == name) {
            return Some((stage, name.to_owned()));
        }
        notices.push(format!(
            "fs-starter: yellow look-unknown kind={kind} name={name} stage={} (the next step of the order holds)",
            stage.as_str()
        ));
    }
    None
}

/// Decides the look: the order of the theme is word, program, global, `admin`; scheme and icon set know no word (program, global, default).
#[must_use]
pub fn resolve(wanted: &Wanted, registry: &dyn ThemeRegistry) -> Look {
    let mut notices = Vec::new();
    let styles = registry.names(ThemeKind::Style);
    let locked = wanted.locked.as_ref().filter(|l| styles.contains(&l.theme));
    if let (Some(l), Some(word)) = (locked, wanted.word.as_deref())
        && word != l.theme
    {
        notices.push(l.ignored_line(word));
    }
    if let Some(l) = wanted
        .locked
        .as_ref()
        .filter(|l| !styles.contains(&l.theme))
    {
        notices.push(format!(
            "fs-starter: yellow look-unknown kind=theme name={} stage=locked (the lock names a theme the registry does not have; the lock is not applied)",
            l.theme
        ));
    }
    let (theme_from, theme) = first_known(
        "theme",
        &[
            (Stage::Locked, locked.map(|l| l.theme.as_str())),
            (
                Stage::Word,
                if locked.is_some() {
                    None
                } else {
                    wanted.word.as_deref()
                },
            ),
            (Stage::Program, wanted.program.theme.as_deref()),
            (Stage::Global, wanted.global.theme.as_deref()),
        ],
        &styles,
        &mut notices,
    )
    .unwrap_or((Stage::Fallback, THEME_FALLBACK.to_owned()));
    let schemes = [SCHEME_SYSTEM, SCHEME_LIGHT, SCHEME_DARK].map(str::to_owned);
    let scheme = first_known(
        "color-scheme",
        &[
            (Stage::Program, wanted.program.scheme.as_deref()),
            (Stage::Global, wanted.global.scheme.as_deref()),
            (Stage::Fallback, None),
        ],
        &schemes,
        &mut notices,
    )
    .map_or_else(|| SCHEME_SYSTEM.to_owned(), |(_, s)| s);
    let mut icons = registry.names(ThemeKind::IconSet);
    icons.push(ICON_SET_OWN.to_owned());
    let icon_set = first_known(
        "icon-set",
        &[
            (Stage::Program, wanted.program.icon_set.as_deref()),
            (Stage::Global, wanted.global.icon_set.as_deref()),
            (Stage::Fallback, None),
        ],
        &icons,
        &mut notices,
    )
    .map_or_else(|| ICON_SET_OWN.to_owned(), |(_, s)| s);
    Look {
        theme,
        theme_from,
        scheme,
        icon_set,
        notices,
    }
}

/// The word `--style NAME` of `args`, if there is one.
#[must_use]
pub fn style_word(args: &[String]) -> Option<String> {
    let at = args.iter().position(|a| a == "--style")?;
    args.get(at + 1).cloned()
}

/// `args` with `--style NAME` set to `name` (an old pair of the word is replaced, never doubled).
#[must_use]
pub fn with_style(args: &[String], name: &str) -> Vec<String> {
    let mut out = args.to_vec();
    if let Some(at) = out.iter().position(|a| a == "--style") {
        out.drain(at..(at + 2).min(out.len()));
    }
    out.push("--style".to_owned());
    out.push(name.to_owned());
    out
}

/// A theme the administrator locked: nobody changes it, not even the word `--style`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locked {
    /// The locked theme name.
    pub theme: String,
    /// The reason, as the administrator wrote it.
    pub reason: String,
    /// Who locked (an actor reference).
    pub by: String,
}

impl Locked {
    /// The line that says the word is ignored (who, why, where to set).
    #[must_use]
    pub fn ignored_line(&self, word: &str) -> String {
        format!(
            "fs-starter: yellow look-word-ignored word={word} locked={} by={} reason={} (the theme is locked; settable in fs-settings: fs.look.theme)",
            self.theme, self.by, self.reason
        )
    }
}

/// The words for the window host: `--style NAME` always (replaced, never doubled); `--color-scheme` and `--icon-set` only when the window host
/// knows the word (`supports`, asked with the word itself). A value that cannot be handed over yet is said once (`yellow look-not-applied`),
/// never dropped silently; the defaults (`system`, `style`) and a word the start already has need nothing. A theme the registry does not
/// have (a locked name that is not installed) is drawn as `admin` with a line (`yellow look-not-drawable`).
#[must_use]
pub fn hand_over(
    args: &[String],
    look: &Look,
    drawable: &dyn Fn(&str) -> bool,
    supports: &dyn Fn(&str) -> bool,
) -> (Vec<String>, Vec<String>) {
    let mut lines = Vec::new();
    let theme = if drawable(&look.theme) {
        look.theme.as_str()
    } else {
        lines.push(format!(
            "fs-starter: yellow look-not-drawable name={} (no installed theme and no built-in style of this name; admin is drawn)",
            look.theme
        ));
        THEME_FALLBACK
    };
    let mut out = with_style(args, theme);
    for (word, value, default) in [
        ("--color-scheme", &look.scheme, SCHEME_SYSTEM),
        ("--icon-set", &look.icon_set, ICON_SET_OWN),
    ] {
        // a word of the start wins over a setting and is never doubled
        if value == default || args.iter().any(|a| a == word) {
            continue;
        }
        if supports(word) {
            out.extend([word.to_owned(), value.clone()]);
        } else {
            lines.push(format!(
                "fs-starter: yellow look-not-applied word={word} value={value} (the window host has no such word yet)"
            ));
        }
    }
    (out, lines)
}

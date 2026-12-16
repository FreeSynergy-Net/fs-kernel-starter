//! The data of the graphics check: what the window needs and which panic texts mean a graphics failure (`data/graphics.toml`, one place).
//!
//! Pattern: Specification as data - the table is read once; code only asks it.

use std::sync::OnceLock;

const DATA: &str = include_str!("../../data/graphics.toml");

/// What the file says, read once.
pub(super) struct Rules {
    needs: Vec<(String, Vec<String>)>,
    panics: Vec<String>,
    try_when_unusable: bool,
    force_env: String,
}

/// The rules of the shipped data.
pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| Rules::parse(DATA))
}

impl Rules {
    pub(super) fn parse(text: &str) -> Self {
        let table: toml::Table = text.parse().unwrap_or_default();
        let list = |key: &str| -> Vec<toml::Table> {
            table
                .get(key)
                .and_then(toml::Value::as_array)
                .map(|a| a.iter().filter_map(|v| v.as_table().cloned()).collect())
                .unwrap_or_default()
        };
        let needs = list("needs")
            .iter()
            .filter_map(|t| {
                let os = t.get("os")?.as_str()?.to_owned();
                let backends = t
                    .get("backends")?
                    .as_array()?
                    .iter()
                    .filter_map(|b| b.as_str().map(str::to_owned))
                    .collect();
                Some((os, backends))
            })
            .collect();
        let panics = list("panic")
            .iter()
            .filter_map(|t| Some(t.get("pattern")?.as_str()?.to_owned()))
            .collect();
        let window = table.get("window").and_then(toml::Value::as_table);
        // a missing or broken entry means the safe default: do not open a window that cannot work
        let try_when_unusable = window
            .and_then(|w| w.get("try_when_unusable"))
            .and_then(toml::Value::as_bool)
            .unwrap_or(false);
        let force_env = window
            .and_then(|w| w.get("force_env"))
            .and_then(toml::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        Self {
            needs,
            panics,
            try_when_unusable,
            force_env,
        }
    }

    /// The backends the window can use on `os`; empty where the data says nothing.
    pub(super) fn backends_for(&self, os: &str) -> &[String] {
        self.needs
            .iter()
            .find(|(o, _)| o == os)
            .map_or(&[][..], |(_, b)| b)
    }

    /// Is the window opened although the preflight says `usable=no`? The data default, or `forced` (the environment variable named in the
    /// data holds a non-empty value; the caller reads it, so a test needs no process environment).
    pub(super) fn tries_unusable(&self, forced: bool) -> bool {
        self.try_when_unusable || forced
    }

    /// The name of the environment variable that forces the try (empty when the data names none).
    pub(super) fn force_env(&self) -> &str {
        &self.force_env
    }

    /// Is `text` a graphics failure: does it contain all parts of one pattern, in order?
    pub(super) fn is_graphics_panic(&self, text: &str) -> bool {
        self.panics.iter().any(|p| contains_in_order(text, p))
    }

    /// How many patterns there are.
    #[cfg(test)]
    pub(super) fn pattern_count(&self) -> usize {
        self.panics.len()
    }
}

/// `text` contains every part of `pattern` (parts split at `*`), one after the other.
fn contains_in_order(text: &str, pattern: &str) -> bool {
    let mut rest = text;
    for part in pattern.split('*').filter(|p| !p.is_empty()) {
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three panic texts of the Windows reports (HD Graphics 4000, Windows 10).
    const REPORTED: [&str; 3] = [
        "wgpu error: Validation Error\n\nCaused by:\n  In Texture::create_view\n    Texture with 'layer_texture' label is invalid",
        "called `Result::unwrap()` on an `Err` value: Parent device is lost",
        "Device lost: DXGI_ERROR_DEVICE_REMOVED (0x887A0005)",
    ];

    #[test]
    fn the_table_covers_the_known_reports() {
        for text in REPORTED {
            assert!(rules().is_graphics_panic(text), "not matched: {text}");
        }
    }

    #[test]
    fn an_ordinary_panic_is_no_graphics_failure() {
        for text in [
            "index out of bounds: the len is 3 but the index is 7",
            "called `Option::unwrap()` on a `None` value",
            "layer_texture create_view",
            "Surface::present was called with a bad argument",
        ] {
            assert!(!rules().is_graphics_panic(text), "matched: {text}");
        }
    }

    #[test]
    fn the_data_is_read_and_names_the_needs_of_the_three_systems() {
        assert!(rules().pattern_count() >= 7);
        assert_eq!(rules().backends_for("windows"), ["dx12"]);
        assert_eq!(rules().backends_for("linux"), ["vulkan", "gl"]);
        assert_eq!(rules().backends_for("macos"), ["metal"]);
        assert_eq!(rules().backends_for("plan9"), [] as [String; 0]);
    }

    #[test]
    fn an_unusable_system_is_not_tried_unless_forced() {
        assert!(
            !rules().tries_unusable(false),
            "the shipped default is: do not try"
        );
        assert!(rules().tries_unusable(true));
        assert_eq!(rules().force_env(), "FS_STARTER_TRY_WINDOW");
        assert!(Rules::parse("[window]\ntry_when_unusable = true").tries_unusable(false));
        assert!(
            !Rules::parse("").tries_unusable(false),
            "no entry: the safe default"
        );
    }
}

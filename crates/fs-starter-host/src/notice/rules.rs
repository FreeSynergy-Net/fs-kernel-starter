//! The data of the desktop notification (`data/notice.toml`, one place).
//!
//! Pattern: Specification as data - the table is read once; code only asks it.

use std::sync::OnceLock;
use std::time::Duration;

const DATA: &str = include_str!("../../data/notice.toml");

/// What the file says about the desktop notification.
pub(super) struct Rules {
    pub(super) icon: String,
    pub(super) desktop_entry: String,
    pub(super) wait: Duration,
}

/// The rules of the shipped data.
pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| Rules::parse(DATA))
}

impl Rules {
    /// A missing entry is an empty name; a missing wait is no wait (the start never hangs on a broken file).
    pub(super) fn parse(text: &str) -> Self {
        let table: toml::Table = text.parse().unwrap_or_default();
        let desktop = table.get("desktop").and_then(toml::Value::as_table);
        let value = |key: &str| desktop.and_then(|d| d.get(key));
        let name = |key: &str| {
            value(key)
                .and_then(toml::Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let wait = value("wait_ms")
            .and_then(toml::Value::as_integer)
            .and_then(|ms| u64::try_from(ms).ok())
            .unwrap_or_default();
        Self {
            icon: name("icon"),
            desktop_entry: name("desktop_entry"),
            wait: Duration::from_millis(wait),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_data_names_the_icon_of_the_desktop_file_and_a_wait() {
        let entry = include_str!("../../../../packaging/net.freesynergy.Starter.desktop");
        assert!(entry.contains(&format!("Icon={}", rules().icon)));
        assert_eq!(rules().desktop_entry, "net.freesynergy.Starter");
        assert!(rules().wait > Duration::ZERO);
        assert_eq!(Rules::parse("").wait, Duration::ZERO);
    }
}

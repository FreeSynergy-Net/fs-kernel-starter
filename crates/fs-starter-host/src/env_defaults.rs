//! The environment variables this process gives itself when the person did not set them (`data/env-defaults.toml`: what and why).
//! They are read by libraries (the window toolkit), so they are set before any thread exists.
//!
//! Pattern: Value (the rows of the data decide themselves which of them apply to a given environment).

use std::ffi::{OsStr, OsString};

const DATA: &str = include_str!("../data/env-defaults.toml");

/// One row: a variable and the value it gets when nobody set it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Variable {
    name: String,
    value: String,
}

/// The rows of the data.
#[derive(Clone, Debug, PartialEq, Eq)]
struct EnvDefaults(Vec<Variable>);

impl EnvDefaults {
    /// A row without a name or a value is no row (a test proves the shipped data has none of those).
    fn parse(text: &str) -> Self {
        let rows = text
            .parse::<toml::Table>()
            .ok()
            .and_then(|mut doc| doc.remove("variable"));
        let text_of = |row: &toml::Value, key: &str| row.get(key)?.as_str().map(str::to_owned);
        Self(
            rows.as_ref()
                .and_then(toml::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|row| {
                    Some(Variable {
                        name: text_of(row, "name")?,
                        value: text_of(row, "value")?,
                    })
                })
                .collect(),
        )
    }

    /// The rows to set: those whose variable `current` does not know (set but empty is set).
    fn missing<'a>(
        &'a self,
        current: impl Fn(&str) -> Option<OsString> + 'a,
    ) -> impl Iterator<Item = (&'a OsStr, &'a OsStr)> {
        self.0
            .iter()
            .filter(move |v| current(&v.name).is_none())
            .map(|v| (OsStr::new(&v.name), OsStr::new(&v.value)))
    }
}

/// Gives this process the variables of the data it does not have yet; never changes one that is set.
///
/// # Safety
/// The process has no second thread: call it first thing in `main`. (Changing the environment while another thread reads it is
/// undefined behaviour.)
pub unsafe fn apply() {
    let defaults = EnvDefaults::parse(DATA);
    for (name, value) in defaults.missing(|name| std::env::var_os(name)) {
        // SAFETY: the contract of this function: no other thread exists
        unsafe { std::env::set_var(name, value) };
    }
}

#[cfg(any(feature = "linked", test))]
/// [`apply`] where the process can see that it is safe, else nothing: for a public way whose caller may already run threads.
pub(crate) fn apply_if_alone() {
    let threads = std::fs::read_dir("/proc/self/task")
        .ok()
        .map(Iterator::count);
    if may_change_environment(cfg!(windows), threads) {
        // SAFETY: the system's environment calls are thread-safe (Windows), or this is the only thread and so none can read meanwhile
        unsafe { apply() };
    } else {
        eprintln!("fs-starter: yellow env-defaults-not-set cause=not-single-threaded");
    }
}

#[cfg(any(feature = "linked", test))]
/// Whether the environment may be changed now. `threads`: how many the process has, `None` when the system does not tell.
fn may_change_environment(thread_safe_calls: bool, threads: Option<usize>) -> bool {
    thread_safe_calls || threads == Some(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set_for(current: &[(&str, &str)]) -> Vec<(String, String)> {
        let data = EnvDefaults::parse(
            "[[variable]]\nname = \"A\"\nvalue = \"1\"\n[[variable]]\nname = \"B\"\nvalue = \"two\"\n",
        );
        data.missing(|name| {
            current
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| OsString::from(v))
        })
        .map(|(n, v)| (n.to_string_lossy().into(), v.to_string_lossy().into()))
        .collect()
    }

    #[test]
    fn only_what_nobody_set_is_set_and_an_empty_value_counts_as_set() {
        let owned = |n: &str, v: &str| (n.to_owned(), v.to_owned());
        assert_eq!(set_for(&[]), [owned("A", "1"), owned("B", "two")]);
        assert_eq!(set_for(&[("A", "0")]), [owned("B", "two")]);
        assert_eq!(set_for(&[("A", ""), ("B", "x")]), []);
    }

    #[test]
    fn the_environment_changes_only_alone_or_where_the_calls_are_thread_safe() {
        assert!(may_change_environment(false, Some(1)));
        assert!(may_change_environment(true, Some(7)));
        assert!(may_change_environment(true, None));
        assert!(!may_change_environment(false, Some(2)));
        assert!(!may_change_environment(false, None));
    }

    #[test]
    fn the_shipped_data_reads_row_by_row_and_holds_the_motion_fix() {
        let rows = EnvDefaults::parse(DATA).0;
        let headers = DATA.lines().filter(|l| l.trim() == "[[variable]]").count();
        assert_eq!(rows.len(), headers);
        assert!(
            rows.iter()
                .any(|v| v.name == "BLINC_MOTION_PROMOTION" && v.value == "1")
        );
    }
}

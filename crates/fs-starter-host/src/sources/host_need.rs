//! The version need of a host (`">= 0.4"`, `">= 0.4.1"`) and the version a host says: read ONCE into a value.
//!
//! Pattern: Value object (parse, don't validate: a text that is not a need never becomes one).

use semver::Version;

/// "At least this version": the only form a host need has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct HostNeed(Version);

impl HostNeed {
    /// `>= major.minor` or `>= major.minor.patch` (a missing patch is 0, a missing minor is 0).
    ///
    /// # Errors
    /// `()` for anything else: no `>=`, a part that is not a plain number, more than three parts.
    pub(super) fn parse(text: &str) -> Result<Self, ()> {
        let rest = text.trim().strip_prefix(">=").ok_or(())?;
        lenient(rest.trim()).map(Self).ok_or(())
    }

    /// Does a host of version `have` meet the need?
    pub(super) fn met_by(&self, have: &Version) -> bool {
        *have >= self.0
    }
}

/// The version a host says: the last word of its first line (`fs-object-host 0.4.1`, `v0.4`).
pub(super) fn said_version(text: &str) -> Option<Version> {
    let word = text.lines().next()?.split_whitespace().next_back()?;
    lenient(word.strip_prefix('v').unwrap_or(word))
}

/// One to three plain numbers separated by dots.
fn lenient(text: &str) -> Option<Version> {
    let mut parts = [0u64; 3];
    for (count, p) in text.split('.').enumerate() {
        if count == 3 || p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        parts[count] = p.parse().ok()?;
    }
    Some(Version::new(parts[0], parts[1], parts[2]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_need_is_at_least_and_only_that() {
        let need = HostNeed::parse(">= 0.4").unwrap();
        assert!(need.met_by(&Version::new(0, 4, 0)) && need.met_by(&Version::new(1, 0, 0)));
        assert!(!need.met_by(&Version::new(0, 3, 9)));
        assert_eq!(
            HostNeed::parse(" >=0.4.1 ").unwrap().0,
            Version::new(0, 4, 1)
        );
        for bad in [
            "",
            ">=",
            "0.4",
            "^0.4",
            "> 0.4",
            ">= x.y",
            ">= 1.2.3.4",
            ">= 0..1",
            ">= -1",
            ">= 0.4 <1",
        ] {
            assert!(HostNeed::parse(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_host_says_its_version_in_the_last_word_of_the_first_line() {
        assert_eq!(
            said_version("fs-object-host 0.4.1\nmore"),
            Some(Version::new(0, 4, 1))
        );
        assert_eq!(said_version("v0.5"), Some(Version::new(0, 5, 0)));
        assert_eq!(said_version(""), None);
        assert_eq!(said_version("fs-object-host unknown"), None);
    }
}

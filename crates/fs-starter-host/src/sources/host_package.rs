//! The program that hosts a module that has only data (a sheet module): the facts about it, in ONE place.
//!
//! The facts come from the tool constant `HOST_PACKAGE` of the host owner (C5, `fs-object-host`): the program has a FIXED name, is a kind
//! `cli` rpm (`/usr/bin/fs-object-host`), answers `--version` with exit 0, and takes `--module <name>` and `--modules <folder>`. The
//! catalog of a module never names the program: its key `host` holds only the version need of the host.
//!
//! Pattern: Value (named data; nothing here decides, the readers ask it).

/// What the starter knows about the host program of sheet modules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct HostPackage {
    /// The key of `catalog/commands.json` whose value is the version need of the host (`">= 0.4"`).
    pub key: &'static str,
    /// The bare name of the host program (the ending of the system is added where the file is looked for).
    pub program: &'static str,
    /// The word that gives the name of the module.
    pub module_arg: &'static str,
    /// The word that gives the folder the module folders stand in.
    pub modules_arg: &'static str,
    /// The word that makes the program say its version and end with exit 0.
    pub version_arg: &'static str,
    /// The most the program may take to say its version, in milliseconds (a default; [`Self::limits`] keeps it between the bounds).
    pub version_ms: u64,
    /// The most bytes of its answer that are read (a default; [`Self::limits`] keeps it between the bounds).
    pub version_bytes: usize,
    /// The only `PATH` the version question runs with (the rest of the environment of the starter is not handed on).
    pub probe_path: &'static str,
}

/// The bounds no data may leave: a time below the floor is no time to start a program, and a time or an answer above the ceiling lets
/// a hung or chatty file hold the starter (stricter yes, weaker never).
pub(super) const MS_BOUNDS: (u64, u64) = (200, 30_000);
/// The bounds of the bytes of the answer.
pub(super) const BYTES_BOUNDS: (usize, usize) = (64, 65_536);

impl HostPackage {
    /// The host of the packages of today.
    pub(super) const STANDARD: Self = Self {
        key: "host",
        program: "fs-object-host",
        module_arg: "--module",
        modules_arg: "--modules",
        version_arg: "--version",
        version_ms: 5_000,
        version_bytes: 4_096,
        probe_path: "/usr/bin:/bin",
    };

    /// The time and the bytes of the version question, the data kept inside [`MS_BOUNDS`] and [`BYTES_BOUNDS`].
    pub(super) fn limits(&self) -> (std::time::Duration, usize) {
        (
            std::time::Duration::from_millis(self.version_ms.clamp(MS_BOUNDS.0, MS_BOUNDS.1)),
            self.version_bytes.clamp(BYTES_BOUNDS.0, BYTES_BOUNDS.1),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limits_stay_inside_their_bounds_whatever_the_data_says() {
        let at = |ms, bytes| HostPackage {
            version_ms: ms,
            version_bytes: bytes,
            ..HostPackage::STANDARD
        };
        let (t, b) = at(0, 0).limits();
        assert_eq!(
            (u64::try_from(t.as_millis()).unwrap(), b),
            (MS_BOUNDS.0, BYTES_BOUNDS.0)
        );
        let (t, b) = at(u64::MAX, usize::MAX).limits();
        assert_eq!(
            (u64::try_from(t.as_millis()).unwrap(), b),
            (MS_BOUNDS.1, BYTES_BOUNDS.1)
        );
        let (t, b) = HostPackage::STANDARD.limits();
        assert_eq!((u64::try_from(t.as_millis()).unwrap(), b), (5_000, 4_096));
    }
}

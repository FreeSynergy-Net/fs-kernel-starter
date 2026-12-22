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
    /// The most the program may take to say its version, in milliseconds.
    pub version_ms: u64,
    /// The most bytes of its answer that are read.
    pub version_bytes: usize,
}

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
    };
}

//! The value types of the registry: who asks, what a command may do, its help, an item, the set of a module and why a set is refused.
//!
//! Pattern: Value objects (plain data, no behaviour beyond reading a word and showing a refusal as a coded line).

use std::fmt;

use fs_components_commands::{Command, CommandId};

use crate::sources::range::Version;

/// What a command may do with the data (the `access` of the exchange file).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Only reads.
    Read,
    /// Changes data.
    Write,
    /// Deletes data.
    Delete,
}

impl Access {
    pub(super) fn parse(word: &str) -> Option<Self> {
        match word {
            "read" => Some(Self::Read),
            "write" => Some(Self::Write),
            "delete" => Some(Self::Delete),
            _ => None,
        }
    }
}

/// The help of a command: a topic and the text in both languages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Help {
    /// The help topic (also the label of the command).
    pub topic: String,
    /// English text.
    pub en: String,
    /// German text.
    pub de: String,
}

/// One command of a module with what the file says about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The command (its label is the help topic).
    pub command: Command,
    /// The raw contract key (`card.move`): what the service is asked for; the id is `<module>.<key>`.
    pub key: String,
    /// What it may do.
    pub access: Access,
    /// Its help.
    pub help: Help,
    /// The call as written in the file; kept, never run.
    pub call: Option<String>,
}

/// The command set of one module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleSet {
    /// The name of the module; every id starts with `<name>.`.
    pub module: String,
    /// The version of the set (`Major.Minor`).
    pub version: String,
    /// The version of the module's own contract (`contract_version`).
    pub contract_version: Version,
    /// The commands.
    pub items: Vec<Item>,
    /// Raw keys the contract list of this host does not know (a newer module): left out of `items`, never offered, said by
    /// `--check-system`. Empty for a set that did not come from a file.
    pub skipped: Vec<String>,
}

/// A module the registry took in, also one that brought no command (a sheet module has only data kinds).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleRow {
    /// The name of the module.
    pub module: String,
    /// The version of the module's set.
    pub version: String,
    /// The contract version of the module's set.
    pub contract_version: Version,
}

/// Why the file of a set cannot be read as one. A closed set; the words are printed and decided only here.
///
/// Pattern: Value object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Not JSON.
    Json,
    /// No `module`.
    Module,
    /// No `version` or not `Major.Minor`.
    Version,
    /// A `contract_version` that is not `x.y.z`.
    ContractVersion,
    /// No `contract` or not the module.
    Contract,
    /// No `scope` or not `own-contract`.
    Scope,
    /// No command, and no kind to stand for them.
    Commands,
    /// `kinds` that is not a non-empty list of objects.
    Kinds,
    /// A given `id` that is not a text.
    CommandId,
    /// A given `id` that is not `<module>.<capability>`.
    CommandIdDiffers,
    /// A command without `capability`.
    CommandCapability,
    /// No command of the file has a known `capability`.
    CommandCapabilityUnknown,
    /// No `access` or an unknown word.
    CommandAccess,
    /// No whole `help`.
    CommandHelp,
    /// The file cannot be read.
    ReadFailed,
    /// A link where a plain folder or file belongs.
    Symlink,
    /// Over the size limit.
    TooLarge,
    /// An entry of the modules folder cannot be read.
    EntryFailed,
    /// The modules folder cannot be read (what the system said).
    Folder(String),
}

impl fmt::Display for Cause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Json => "json",
            Self::Module => "module",
            Self::Version => "version",
            Self::ContractVersion => "contract_version",
            Self::Contract => "contract",
            Self::Scope => "scope",
            Self::Commands => "commands",
            Self::Kinds => "kinds",
            Self::CommandId => "command-id",
            Self::CommandIdDiffers => "command-id-differs",
            Self::CommandCapability => "command-capability",
            Self::CommandCapabilityUnknown => "command-capability-unknown",
            Self::CommandAccess => "command-access",
            Self::CommandHelp => "command-help",
            Self::ReadFailed => "read-failed",
            Self::Symlink => "symlink",
            Self::TooLarge => "too-large",
            Self::EntryFailed => "entry-failed",
            Self::Folder(e) => return write!(f, "folder: {e}"),
        })
    }
}

/// Why a set was refused (all reasons are given at once; nothing is added then).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A bot asked.
    Bot,
    /// The set is not from a bundled module and has no good signature.
    NotTrusted,
    /// The module has no name, the name `app` (the name space of the shell), or not the name of its folder.
    ModuleName(String),
    /// A command with the prefix `app.`.
    ReservedPrefix(CommandId),
    /// A command outside the name space of its module.
    OutsideNamespace(CommandId),
    /// The id is there already (the shell's, another module's, or twice in this set).
    Conflict(CommandId),
    /// An id with a character outside `[a-z0-9_-]` (segments split by dots) or not `<module>.<name>`: the whole set is refused.
    BadId(String),
    /// The file cannot be read as a set.
    Unreadable(Cause),
    /// The file has no `contract_version`: the module is from before it and has to be updated.
    TooOld,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bot => write!(f, "bot-may-not-extend-commands"),
            Self::NotTrusted => write!(f, "command-set-not-trusted"),
            Self::ModuleName(n) => write!(f, "command-set-module-name: {n:?}"),
            Self::ReservedPrefix(id) => write!(f, "command-reserved-prefix: {:?}", id.as_str()),
            Self::OutsideNamespace(id) => write!(f, "command-outside-namespace: {:?}", id.as_str()),
            Self::Conflict(id) => write!(f, "command-conflict: {:?}", id.as_str()),
            Self::BadId(id) => write!(f, "command-bad-id: {id:?}"),
            Self::Unreadable(c) => write!(f, "command-set-unreadable: {c}"),
            Self::TooOld => write!(f, "module-too-old: no contract_version"),
        }
    }
}

/// Who asks to extend the set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Actor {
    /// A person with the right to install.
    Person,
    /// A bot: never extends the command set (rule of the bot rights).
    Bot,
}

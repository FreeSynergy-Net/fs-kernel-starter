//! Reading the command set of a module: `<modules>/<module>/catalog/commands.json`, the file `fs-capture` ships (`catalog/commands.json`
//! @a9ca621). Mandatory: `module` (= the folder name), `contract_version` (`x.y.z`, what a need of a description is compared with), `contract` (= module) and a
//! list `commands` (may be empty); optional, checked when present: `version` (`Major.Minor`), `scope` (`own-contract`); per command `capability` (the contract key, `card.move`; the HOST binds `<module>.<key>`), `access` (`read`/`write`/`delete`) and
//! `help` (`topic` and `text`); a `commands` without any command is a sheet-only module. `text` has two shapes, both read: the inline map `{"en": .., "de": ..}` (the temporary `read_inline_help`), or the NAME of a text object
//! (`"workflow.help.get"`) that the module's own packed texts (`catalog/texts/`, see `read_texts`) answer in `en` and `de`; a name needs a file read
//! from disk (`parse` alone has no folder and refuses it). `call` is kept as text and never run.
//!
//! Pattern: Reader (one parser from the file's text to the value types; a file that cannot be read is a coded refusal).

use std::fs;
use std::io::Read;
use std::path::Path;

use fs_components_commands::Command;
use serde_json::Value;

use super::model::{Access, Cause, Help, Item, ModuleSet, Refusal};
use super::read_ids;
use super::read_inline_help;
use super::read_texts::ModuleTexts;
use crate::sources::range::version as three_parts;

fn bad(c: Cause) -> Refusal {
    Refusal::Unreadable(c)
}

fn text<'a>(v: &'a Value, key: &str, cause: &Cause) -> Result<&'a str, Refusal> {
    v.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| bad(cause.clone()))
}

/// Read the exchange file of a set of the module in the folder `folder`.
///
/// # Errors
/// [`Refusal::Unreadable`] with the cause (`json`, `module`, `version`, `contract_version`, `contract`, `scope`, `commands`, `kinds`, `command-id`,
/// `command-id-differs`, `command-capability`, `command-capability-unknown` (files read from disk only), `command-access`, `command-help`); [`Refusal::ModuleName`] if `module` is not the folder name; [`Refusal::TooOld`] without `contract_version`.
pub fn parse(text_in: &str, folder: &str) -> Result<ModuleSet, Refusal> {
    parse_in(text_in, folder, None)
}

/// [`parse`] of a file read from `<module>/catalog` (`catalog`): the help of a command may name a text object of the texts there.
fn parse_in(text_in: &str, folder: &str, catalog: Option<&Path>) -> Result<ModuleSet, Refusal> {
    let mut texts = ModuleTexts::new(catalog);
    let doc: Value = serde_json::from_str(text_in).map_err(|_| bad(Cause::Json))?;
    let module = text(&doc, "module", &Cause::Module)?;
    if module != folder {
        return Err(Refusal::ModuleName(module.to_owned()));
    }
    // `version` and `scope` are optional (a newer blueprint writes neither): absent is accepted, present is checked as always.
    let version = match doc.get("version") {
        None => None,
        Some(v) => Some(
            v.as_str()
                .filter(|v| super::valid_version(v))
                .ok_or_else(|| bad(Cause::Version))?,
        ),
    };
    if text(&doc, "contract", &Cause::Contract)? != module {
        return Err(bad(Cause::Contract));
    }
    if doc
        .get("scope")
        .is_some_and(|s| s.as_str() != Some("own-contract"))
    {
        return Err(bad(Cause::Scope));
    }
    // an empty list is a sheet-only module (kinds, no commands): valid with zero items; anything but a list is refused
    let list = doc
        .get("commands")
        .and_then(Value::as_array)
        .ok_or_else(|| bad(Cause::Commands))?;
    // a sheet module has its data kinds and may have no commands of its own (an empty list is valid): `kinds`, when there, must be well formed
    let kinds = doc.get("kinds").map(is_kinds);
    if kinds == Some(false) {
        return Err(bad(Cause::Kinds));
    }
    // The identity of the module is the folder the file was read from (`module == folder` is checked above), never a field the file
    // sets freely. The id is derived from it and from the key `capability`; a given `id` must equal it (see `read_ids`).
    let mut items = Vec::new();
    for c in list {
        let key = text(c, "capability", &Cause::CommandCapability)?;
        let id = read_ids::derive(folder, key);
        read_ids::check_explicit(c, folder, &id)?;
        // a key twice in one file is refused here, not only when the set is added
        if items.iter().any(|i: &Item| i.command.id.as_str() == id) {
            return Err(Refusal::Conflict(id.as_str().into()));
        }
        let access = Access::parse(text(c, "access", &Cause::CommandAccess)?)
            .ok_or_else(|| bad(Cause::CommandAccess))?;
        let h = c.get("help").ok_or_else(|| bad(Cause::CommandHelp))?;
        let t = h.get("text").ok_or_else(|| bad(Cause::CommandHelp))?;
        let topic = text(h, "topic", &Cause::CommandHelp)?.to_owned();
        // two shapes, chosen by the JSON type; anything else is refused, never guessed
        let (en, de) = match t {
            Value::String(name) => texts.resolve(name)?,
            Value::Object(_) => read_inline_help::read(t)?,
            _ => return Err(bad(Cause::CommandHelp)),
        };
        let help = Help { topic, en, de };
        items.push(Item {
            command: Command::new(
                id.as_str(),
                c.get("label")
                    .and_then(Value::as_str)
                    .unwrap_or(help.topic.as_str()),
            ),
            key: key.to_owned(),
            access,
            help,
            call: c.get("call").and_then(Value::as_str).map(str::to_owned),
        });
    }
    // no key: a module from before it, refused (no fallback to `version`); there but not x.y.z: unreadable, like `version`
    let contract_version = doc
        .get("contract_version")
        .ok_or(Refusal::TooOld)?
        .as_str()
        .and_then(|t| three_parts(t).ok())
        .ok_or_else(|| bad(Cause::ContractVersion))?;
    Ok(ModuleSet {
        module: folder.to_owned(),
        // no `version` in the file: the one version it states, the contract version, is shown
        version: version.map_or_else(|| contract_version.to_string(), str::to_owned),
        contract_version,
        items,
        skipped: Vec::new(),
    })
}

/// A list of objects (an empty one is a sheet-only module without data kinds yet).
fn is_kinds(v: &Value) -> bool {
    v.as_array().is_some_and(|a| a.iter().all(Value::is_object))
}

/// The first raw key of `set` that is not on the contract list (`capabilities.txt`, via `fs_kernel_interfaces::capabilities::is_known`).
#[must_use]
pub fn unknown_capability(set: &ModuleSet) -> Option<&str> {
    set.items
        .iter()
        .map(|i| i.key.as_str())
        .find(|k| !fs_kernel_interfaces::capabilities::is_known(k))
}

/// The biggest file read (a set is a few KiB).
pub(crate) const MAX_BYTES: u64 = 256 * 1024;

/// Is there a file to read in the module folder? `Ok(false)`: no (not a module folder). A symlink (the folder, `catalog` or the file),
/// something that is not a plain file, or a file over [`MAX_BYTES`] is refused, never followed.
pub(crate) fn check(folder: &Path, file: &Path) -> Result<bool, Refusal> {
    let link = |p: &Path| fs::symlink_metadata(p);
    let meta = link(folder).map_err(|_| bad(Cause::ReadFailed))?;
    if meta.file_type().is_symlink() {
        return Err(bad(Cause::Symlink));
    }
    if !meta.is_dir() {
        return Ok(false);
    }
    if link(&folder.join("catalog")).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(bad(Cause::Symlink));
    }
    let Ok(m) = link(file) else { return Ok(false) };
    if m.file_type().is_symlink() {
        return Err(bad(Cause::Symlink));
    }
    if !m.is_file() {
        return Ok(false);
    }
    if m.len() > MAX_BYTES {
        return Err(bad(Cause::TooLarge));
    }
    Ok(true)
}

/// Open the file without following a link: on unix `O_NOFOLLOW` makes the open itself fail if the last part was swapped for a link
/// after [`check`]. On Windows `FILE_FLAG_OPEN_REPARSE_POINT` does the same: a symlink or junction is opened as the link itself and not
/// as its target, so the target of a swapped link is never opened here; the handle comparison in `SystemPackaged`
/// (`same_file`, refuses a link at the path) and the place check hold the rest.
pub(crate) fn open_plain(file: &Path) -> std::io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // `FILE_FLAG_OPEN_REPARSE_POINT` (winbase.h): open the link itself, never follow it.
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    options.open(file)
}

/// Read the file of one module (checked by [`check`]) as the set of the module `name` (the folder name): opened without following a
/// link and read at most [`MAX_BYTES`] + 1 bytes, so a file swapped after the check is neither followed nor read without a limit.
pub(super) fn read_folder(file: &Path, name: &str) -> Result<ModuleSet, Refusal> {
    let f = open_plain(file).map_err(|_| bad(Cause::ReadFailed))?;
    read_handle(f, file, name)
}

/// The same from an already opened file (the caller keeps the identity of the file it checked); `file` is its path (the texts of the module
/// are `catalog/texts/` next to it).
pub(super) fn read_handle(f: fs::File, file: &Path, name: &str) -> Result<ModuleSet, Refusal> {
    let mut bytes = Vec::new();
    f.take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| bad(Cause::ReadFailed))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(bad(Cause::TooLarge));
    }
    let text = String::from_utf8(bytes).map_err(|_| bad(Cause::ReadFailed))?;
    finish(parse_in(&text, name, file.parent())?)
}

/// The set of the module `name` out of the text of its `commands.json`.
#[cfg(feature = "linked")]
pub(super) fn read_text(text: &str, name: &str) -> Result<ModuleSet, Refusal> {
    finish(parse(text, name)?)
}

fn finish(mut set: ModuleSet) -> Result<ModuleSet, Refusal> {
    // A file read from disk: a `capability` that is not a key of the contract list `capabilities.txt` of fs-interfaces (the one list,
    // `fs_kernel_interfaces::capabilities`, the version this host is built with) is a command of a NEWER module: only that command is left
    // out and kept in `skipped` (said by `--check-system`, never silent). Not in `parse`: that reads the syntax only. A file with no
    // known command left is refused as before; a flaw of the file (json, type, symlink, size) was refused above, never tolerated.
    let (known, unknown): (Vec<Item>, Vec<Item>) = set
        .items
        .into_iter()
        .partition(|i| fs_kernel_interfaces::capabilities::is_known(&i.key));
    if known.is_empty() && !unknown.is_empty() {
        return Err(bad(Cause::CommandCapabilityUnknown));
    }
    set.items = known;
    set.skipped = unknown.into_iter().map(|i| i.key).collect();
    Ok(set)
}

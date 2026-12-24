//! What a module says about its forms: `<module>/catalog/forms.json`, in the same plain way as `commands.json` (the same careful
//! open: no symlink, at most 256 KiB). A list of `{name, version, type, map, fields}`; `map` is channel to field name (or a list of
//! field names), `fields` is field name to the basic type word of the type catalog. Only names (ADR 0097 E4), never a path or a call.
//!
//! Pattern: Reader (text to `ModuleForm`, and the text of `commands.json` to the declarations of its commands, through the reader of the contract; a file that cannot be read is a cause word, never a half result).

use std::io::Read;
use std::path::Path;

use fs_forms_bind::{Basic, FormRef, ModuleForm};
use fs_forms_run::{DeclaredCommand, FormData, FormRecords};
use serde_json::Value;

use super::catalog::{FolderCatalog, ModuleCatalog};
use super::entries::Entry;
use crate::registry::read::{MAX_BYTES, check, open_plain};

/// The field type of a word of `forms.json`; the words are those of the contract (`Basic::name`). The contract has no way yet from a
/// word to its type, so the types are named here once; `declared_basic_tests.rs` holds the list complete.
fn basic(word: &str) -> Option<Basic> {
    use Basic::{
        Bool, Choice, Date, DateTime, Duration, Email, Image, Keywords, Link, Measure,
        MultilineText, Number, Phone, Reference, Text, Whole,
    };
    [
        Text,
        Email,
        Phone,
        Number,
        Bool,
        Date,
        DateTime,
        Choice,
        Reference,
        Keywords,
        Link,
        Image,
        MultilineText,
        Whole,
        Duration,
        Measure,
    ]
    .into_iter()
    .find(|b| b.name() == word)
}

fn names(v: &Value) -> Option<Vec<String>> {
    match v {
        Value::String(s) => Some(vec![s.clone()]),
        Value::Array(a) => a.iter().map(|s| s.as_str().map(str::to_owned)).collect(),
        _ => None,
    }
}

/// The version of a FORM: `Major.Minor.Patch` (the one spelling, `forms::key`) or the short `Major.Minor` (a tolerant reader, as
/// `Major.Minor.0`), read by `fs_kernel_interfaces::forms::parse_key`. `fs_forms_bind::FormRef` keeps major and minor only: a patch of a form is
/// never raised and does not count, so it is dropped here.
fn form_version(text: &str) -> Option<(u32, u32)> {
    let (_, v) = fs_kernel_interfaces::forms::parse_key(&format!("form@{}", text.trim()))?;
    Some((u32::try_from(v.major).ok()?, u32::try_from(v.minor).ok()?))
}

/// The entries (form and `type`) of the text of a `forms.json`.
///
/// One form whose field type word this host does not know (a module newer than the host) is left out and said on stderr
/// (`form-skipped`): the other forms of the module still show. Every other flaw refuses the whole file.
///
/// # Errors
/// A cause word: `json`, `list`, `name`, `version`, `type`, `map`, `fields`.
pub fn parse_entries(text: &str) -> Result<Vec<Entry>, &'static str> {
    let doc: Value = serde_json::from_str(text).map_err(|_| "json")?;
    let list = doc.as_array().ok_or("list")?;
    let mut out = Vec::new();
    for f in list {
        match entry(f) {
            Ok(e) => out.push(e),
            Err(UNKNOWN_FIELD_TYPE) => {}
            Err(flaw) => return Err(flaw),
        }
    }
    Ok(out)
}

/// The cause word of a form that is left out for an unknown field type (it never leaves the reader).
const UNKNOWN_FIELD_TYPE: &str = "basic";

/// One form of the list.
fn entry(f: &Value) -> Result<Entry, &'static str> {
    let name = f.get("name").and_then(Value::as_str).ok_or("name")?;
    let (major, minor) = f
        .get("version")
        .and_then(Value::as_str)
        .and_then(form_version)
        .ok_or("version")?;
    let map = f
        .get("map")
        .and_then(Value::as_object)
        .ok_or("map")?
        .iter()
        .map(|(c, v)| names(v).map(|n| (c.clone(), n)).ok_or("map"))
        .collect::<Result<Vec<_>, _>>()?;
    let mut fields = Vec::new();
    for (n, w) in f.get("fields").and_then(Value::as_object).ok_or("fields")? {
        let word = w.as_str().ok_or("fields")?;
        let Some(b) = basic(word) else {
            eprintln!(
                "fs-starter: yellow form-skipped form={name} field={n} field-type={word} (a word this host does not know)"
            );
            return Err(UNKNOWN_FIELD_TYPE);
        };
        fields.push((n.clone(), b));
    }
    // a missing `type` is the empty word (an older file); a `type` that is not text is a flaw
    let data_type = match f.get("type") {
        None => String::new(),
        Some(t) => t.as_str().ok_or("type")?.to_owned(),
    };
    Ok(Entry {
        data_type: data_type.clone(),
        form: ModuleForm {
            data_type,
            form: FormRef {
                name: name.to_owned(),
                major,
                minor,
            },
            map,
            fields,
        },
    })
}

/// The forms of the text of a `forms.json`, without their types (what the check shows).
///
/// # Errors
/// As [`parse_entries`].
pub fn parse(text: &str) -> Result<Vec<ModuleForm>, &'static str> {
    parse_entries(text).map(|e| e.into_iter().map(|e| e.form).collect())
}

/// The text of `<folder>/catalog/<name>` read the careful way (no symlink, at most 256 KiB); `None` where the file is not there.
pub(super) fn read_catalog_text(folder: &Path, name: &str) -> Result<Option<String>, &'static str> {
    let file = folder.join("catalog").join(name);
    match check(folder, &file) {
        Ok(false) => return Ok(None),
        Ok(true) => {}
        Err(crate::registry::Refusal::Unreadable(c)) => {
            return Err(if c == crate::registry::Cause::Symlink {
                "symlink"
            } else {
                "too-large"
            });
        }
        Err(_) => return Err("read-failed"),
    }
    let mut bytes = Vec::new();
    open_plain(&file)
        .and_then(|f| f.take(MAX_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|_| "read-failed")?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("too-large");
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| "read-failed")
}

/// The entries of the module in `folder` (`catalog/forms.json`). A module without the file offers no form (an empty list).
///
/// # Errors
/// A cause word: the ones of [`parse`], `symlink` / `too-large` / `read-failed` for the file.
pub fn read_entries(folder: &Path) -> Result<Vec<Entry>, &'static str> {
    entries_in(&FolderCatalog(folder.to_path_buf()))
}

/// [`read_entries`] of any catalog.
pub(super) fn entries_in(catalog: &dyn ModuleCatalog) -> Result<Vec<Entry>, &'static str> {
    catalog
        .text("forms.json")?
        .map_or_else(|| Ok(Vec::new()), |t| parse_entries(&t))
}

/// The declarations of the commands of the module in `folder` (`catalog/commands.json`): parameters with their art and limits, the
/// title, `access` and `revert`, as `FormRecords::declared` carries them (read through `Records::command_decl`, so the dialog of a
/// command asks what the MODULE says). The reader is the one of the contract (`fs_kernel_module::read_commands`); this reads the file the careful
/// way. A module without the file declares nothing (an empty list). `commands.json` does not say on what a command works (the page and
/// the row say it with `may`), so the kind stays the default.
///
/// # Errors
/// A cause word: `symlink` / `too-large` / `read-failed` for the file, `commands` for a text the contract reader refuses.
pub fn read_commands(folder: &Path) -> Result<Vec<DeclaredCommand>, &'static str> {
    commands_in(&FolderCatalog(folder.to_path_buf()))
}

/// [`read_commands`] of any catalog.
pub(super) fn commands_in(
    catalog: &dyn ModuleCatalog,
) -> Result<Vec<DeclaredCommand>, &'static str> {
    match catalog.text("commands.json")? {
        None => Ok(Vec::new()),
        Some(text) => {
            fs_kernel_module::read_commands(&text, |_| fs_kernel_module::CommandKind::default())
                .map_err(|_| "commands")
        }
    }
}

/// The declared forms as records without rows: what `form_report` matches (no service needed).
#[must_use]
pub fn bare(forms: Vec<ModuleForm>) -> FormRecords {
    FormRecords {
        provider: String::new(),
        forms: forms
            .into_iter()
            .map(|declared| FormData::read_only(declared, Vec::new()))
            .collect(),
        ..FormRecords::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"[{"name":"tree","version":"1.0","type":"Group",
        "map":{"nodes":"Group","label":["name"]},"fields":{"name":"text","mine":"bool"}}]"#;

    #[test]
    fn a_form_is_read_with_its_map_and_its_basic_types() {
        let forms = parse(GOOD).unwrap();
        assert_eq!(forms[0].form.name, "tree");
        assert_eq!((forms[0].form.major, forms[0].form.minor), (1, 0));
        assert!(
            forms[0]
                .map
                .contains(&("label".to_owned(), vec!["name".to_owned()]))
        );
        assert!(forms[0].fields.contains(&("mine".to_owned(), Basic::Bool)));
    }

    #[test]
    fn a_form_with_an_unknown_field_type_is_left_out_and_the_others_stay() {
        let text = r#"[
            {"name":"new","version":"1.0","map":{},"fields":{"a":"blob"}},
            {"name":"old","version":"1.0","map":{},"fields":{"a":"text"}}]"#;
        let forms = parse(text).unwrap();
        assert_eq!(forms.len(), 1);
        assert_eq!(forms[0].form.name, "old");
        // every other flaw of a later form still refuses the whole file
        let flawed = r#"[{"name":"ok","version":"1.0","map":{},"fields":{}},{"name":"t","version":"x","map":{},"fields":{}}]"#;
        assert_eq!(parse(flawed), Err("version"));
    }

    #[test]
    fn every_flaw_is_named_not_skipped() {
        for (text, cause) in [
            ("{", "json"),
            ("{}", "list"),
            (r#"[{"version":"1.0","map":{},"fields":{}}]"#, "name"),
            (
                r#"[{"name":"t","version":"x","map":{},"fields":{}}]"#,
                "version",
            ),
            (
                r#"[{"name":"t","version":"1.0","map":[],"fields":{}}]"#,
                "map",
            ),
            (
                r#"[{"name":"t","version":"1.0","map":{"a":3},"fields":{}}]"#,
                "map",
            ),
            (r#"[{"name":"t","version":"1.0","map":{}}]"#, "fields"),
        ] {
            assert_eq!(parse(text), Err(cause), "{text}");
        }
    }
}

#[cfg(test)]
mod version_tests {
    use super::form_version;

    #[test]
    fn a_form_version_is_read_as_x_y_z_and_as_the_short_x_y() {
        assert_eq!(form_version("1.2.0"), Some((1, 2)));
        assert_eq!(form_version(" 1.2 "), Some((1, 2)));
        // the patch of a form never counts
        assert_eq!(form_version("1.2.7"), Some((1, 2)));
        for bad in ["1", "x.y", "1.2.3-beta", ""] {
            assert_eq!(form_version(bad), None, "{bad:?}");
        }
    }
}

#[cfg(test)]
mod type_tests {
    use super::parse_entries;

    #[test]
    fn the_type_of_each_entry_is_read_and_two_entries_of_one_form_stay_two() {
        let text = r#"[
            {"name":"rows","version":"1.0.0","type":"Lane","map":{},"fields":{}},
            {"name":"rows","version":"1.0.0","type":"Task","map":{},"fields":{}},
            {"name":"old","version":"1.0","map":{},"fields":{}}]"#;
        let got = parse_entries(text).unwrap();
        let types: Vec<_> = got.iter().map(|e| e.data_type.as_str()).collect();
        assert_eq!(types, ["Lane", "Task", ""]);
        let bad = r#"[{"name":"t","version":"1.0","type":3,"map":{},"fields":{}}]"#;
        assert_eq!(parse_entries(bad), Err("type"));
    }
}

#[cfg(test)]
#[path = "declared_basic_tests.rs"]
mod basic_tests;

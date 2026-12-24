//! The data package: the folder `fs-blueprint new` writes (`scaffold.toml`, `packaging/layout/`, `forms/`). The host reads only the
//! facts it shows (program, skeleton version, the list of frontends the blueprint names); the window of a frontend is `fs-forms-run`'s.
//!
//! Pattern: Value (what a package says about itself) with one reader; a package that cannot be read is a coded line, never a guess.

use std::fs;
use std::path::Path;

use fs_kernel_interfaces::object::{LINK_KEY, LinkPlan};

use crate::frontend_alias::FrontendAliases;
use crate::sources::{DeclaredModules, DeclaredTypes};

/// One `[[frontend]]` of `scaffold.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrontendRef {
    /// `standard`: the id of the frontend (the `id` of its file in `forms/`, the key `--frontend` takes).
    pub id: String,
    /// `layout`: the relative path of its layout file, when named.
    pub layout: Option<String>,
    /// `covers`: what it shows (a word like `all` or a list of commands), as the list of words.
    pub covers: Vec<String>,
}

/// What the package's `scaffold.toml` says about itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// `[program] name`.
    pub program: String,
    /// `[program] skeleton` (the version of the skeleton the package was made for), empty when not named.
    pub skeleton: String,
    /// The `[[frontend]]` list in the order of the file (the first is the one that opens without `--frontend`); the old table
    /// `[frontend]` is a list of one.
    pub frontends: Vec<FrontendRef>,
    /// The `[[frontend-alias]]` rows: old frontend ids and the ids that took their place (a stored choice of an old id still opens).
    pub aliases: FrontendAliases,
    /// `[program] "fs:link"`: which way each part is reached; without the value every part is `process`.
    pub link: LinkPlan,
    /// The `[[module]]` rows of kind `standard`: the only modules a window of this package connects to.
    pub modules: DeclaredModules,
    /// The `[[type]]` rows: which declared module owns which data type (what a `ref:` field is resolved by).
    pub types: DeclaredTypes,
}

/// Read the package at `path`. `Ok(None)`: not a package (a file, or a folder without `scaffold.toml`: another kind of description).
///
/// # Errors
/// The code `package-unreadable` with the cause, when `scaffold.toml` is there but is not TOML, has no `[program] name`, or a
/// `[[frontend]]` has no `standard`, or `"fs:link"` is no link plan.
pub fn read(path: &Path) -> Result<Option<Package>, String> {
    let file = path.join("scaffold.toml");
    if !path.is_dir() || !file.is_file() {
        return Ok(None);
    }
    let bad = |cause: &str| format!("package-unreadable: {}: {cause}", file.display());
    let text = fs::read_to_string(&file).map_err(|_| bad("read-failed"))?;
    let doc: toml::Table = text.parse().map_err(|_| {
        // TOML itself refuses the table and the array under one name: say which of the two readings it was
        let has = |header: &str| text.lines().any(|l| l.trim() == header);
        bad(if has("[frontend]") && has("[[frontend]]") {
            "frontend-both-forms"
        } else {
            "toml"
        })
    })?;
    let text_of = |table: &str, key: &str| {
        doc.get(table)
            .and_then(|t| t.get(key))
            .and_then(toml::Value::as_str)
            .map(str::to_owned)
    };
    let program = text_of("program", "name").ok_or_else(|| bad("program-name-missing"))?;
    let frontends = frontends_of(doc.get("frontend")).map_err(bad)?;
    let aliases = FrontendAliases::from_rows(doc.get("frontend-alias")).map_err(bad)?;
    let link =
        link_of(doc.get("program").and_then(|t| t.get(LINK_KEY))).map_err(|why| bad(&why))?;
    let modules = DeclaredModules::from_rows(doc.get("module"));
    Ok(Some(Package {
        link,
        types: DeclaredTypes::from_rows(doc.get("type"), &modules),
        modules,
        program,
        skeleton: text_of("program", "skeleton").unwrap_or_default(),
        frontends,
        aliases,
    }))
}

/// The link plan of the manifest value; a value that cannot be read refuses the whole package, never "as far as readable".
fn link_of(value: Option<&toml::Value>) -> Result<LinkPlan, String> {
    match value {
        None => Ok(LinkPlan::default()),
        Some(v) => {
            let text = v.as_str().ok_or("link plan is no text")?;
            LinkPlan::read(text).map_err(|no| no.detail().to_owned())
        }
    }
}

/// The frontends of a `scaffold.toml`: `[[frontend]]` is the list, the old table `[frontend]` is a list of one.
// Transition until fs-tasks main and `scaffold_layout` of fs-forms-exchange stand on `[[frontend]]` (cards C2/C1).
fn frontends_of(value: Option<&toml::Value>) -> Result<Vec<FrontendRef>, &'static str> {
    match value {
        None => Ok(Vec::new()),
        Some(toml::Value::Array(list)) => list.iter().map(frontend_of).collect(),
        Some(entry @ toml::Value::Table(_)) => Ok(vec![frontend_of(entry)?]),
        Some(_) => Err("frontend-standard-missing"),
    }
}

/// One frontend; the code of the cause when it names no `standard` or its `covers` is neither a word nor a list of words.
fn frontend_of(entry: &toml::Value) -> Result<FrontendRef, &'static str> {
    let covers = match entry.get("covers") {
        None => Vec::new(),
        Some(toml::Value::String(s)) => vec![s.clone()],
        Some(toml::Value::Array(a)) => a
            .iter()
            .filter_map(toml::Value::as_str)
            .map(str::to_owned)
            .collect(),
        Some(_) => return Err("frontend-covers-type"),
    };
    let id = entry
        .get("standard")
        .and_then(toml::Value::as_str)
        .ok_or("frontend-standard-missing")?;
    Ok(FrontendRef {
        id: id.to_owned(),
        layout: entry
            .get("layout")
            .and_then(toml::Value::as_str)
            .map(str::to_owned),
        covers,
    })
}

/// Whether the words themselves name a frontend (`--frontend ID`): then the person's word is the choice, never a stored one.
#[must_use]
pub fn names_frontend(args: &[String]) -> bool {
    use fs_forms_run::Command;
    matches!(
        fs_forms_run::parse(args),
        Ok(Command::Window(c) | Command::Check(c)) if !c.frontend.is_empty()
    )
}

/// The words with `--frontend <first frontend of the package>` added: only when the words open a package folder
/// (`--description`/bare path) that lists frontends and name none themselves (the order of the file is the author's choice).
/// Everything else is returned as it is.
#[must_use]
pub fn with_standard_frontend(args: &[String]) -> Vec<String> {
    use fs_forms_run::Command;
    let Ok(Command::Window(c) | Command::Check(c)) = fs_forms_run::parse(args) else {
        return args.to_vec();
    };
    let first = match c.description.as_deref().map(read) {
        Some(Ok(Some(p))) if c.frontend.is_empty() => p.frontends.into_iter().next(),
        _ => None,
    };
    let mut out = args.to_vec();
    if let Some(f) = first {
        out.extend(["--frontend".to_owned(), f.id]);
    }
    out
}

/// The line for the person (stderr).
#[must_use]
pub fn line(p: &Package) -> String {
    let names: Vec<&str> = p.frontends.iter().map(|f| f.id.as_str()).collect();
    format!(
        "fs-starter: package {} (skeleton {}), frontends {}",
        p.program,
        if p.skeleton.is_empty() {
            "?"
        } else {
            &p.skeleton
        },
        if names.is_empty() {
            "none named (forms/*.toml is searched)".to_owned()
        } else {
            let layout = p.frontends[0]
                .layout
                .as_deref()
                .map_or_else(String::new, |l| format!(", layout {l}"));
            format!("{} (standard: {}{layout})", names.join(", "), names[0])
        }
    )
}

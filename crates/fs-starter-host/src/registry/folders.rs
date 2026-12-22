//! Reading the module folders of a directory: sorted by name, hidden ones skipped, each `catalog/commands.json` added by the caller's way.
//!
//! Pattern: Template Method (the walk is here; how one file becomes a set is the closure of the caller).

use std::fs;
use std::path::Path;

use super::{Cause, Refusal, Registry, read};

impl Registry {
    pub(super) fn load_folders(
        &mut self,
        dir: &Path,
        add: impl Fn(&mut Self, &Path, &str) -> Result<(), Vec<Refusal>>,
    ) -> std::io::Result<Vec<(String, Vec<Refusal>)>> {
        let mut folders = Vec::new();
        let mut refused = Vec::new();
        for entry in fs::read_dir(dir)? {
            match entry {
                Ok(e) => folders.push(e.path()),
                Err(_) => {
                    refused.push((String::new(), vec![Refusal::Unreadable(Cause::EntryFailed)]));
                }
            }
        }
        folders.sort();
        for folder in folders {
            let label = folder
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            if label.starts_with('.') {
                continue;
            }
            let file = folder.join("catalog").join("commands.json");
            let result = match read::check(&folder, &file) {
                Ok(false) => continue,
                Ok(true) => add(self, &file, &label),
                Err(r) => Err(vec![r]),
            };
            if let Err(why) = result {
                refused.push((label, why));
            }
        }
        Ok(refused)
    }
}

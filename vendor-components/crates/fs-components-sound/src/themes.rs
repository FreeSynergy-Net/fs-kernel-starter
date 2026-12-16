//! The installed sound themes behind the one theme registry.
//!
//! Pattern: Adapter – [`ThemeRegistry`] (kind `Sound`) over the base directories of the Sound Theme Specification that
//! [`FolderSource`] searches, so that a sound set is listed and chosen by name like a style or an icon set. The folder `sound/`
//! of our theme directories is not used: sound themes live where the freedesktop specification puts them.

use fs_components_styles::{ThemeError, ThemeFile, ThemeKind, ThemeRegistry};

use crate::FolderSource;
use crate::port::Origin;

impl ThemeRegistry for FolderSource {
    fn names(&self, kind: ThemeKind) -> Vec<String> {
        if kind != ThemeKind::Sound {
            return Vec::new();
        }
        let mut names: Vec<String> = self
            .bases()
            .iter()
            .filter_map(|b| std::fs::read_dir(&b.dir).ok())
            .flatten()
            .filter_map(Result::ok)
            .filter(|e| e.path().join(kind.index_file()).is_file())
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        names.sort();
        names.dedup();
        names
    }

    fn load(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError> {
        // the list is the check: a path or a hidden name is no entry of a folder
        if !self.names(kind).iter().any(|n| n == name) {
            return Err(ThemeError::NotFound(name.to_owned()));
        }
        for base in self.bases() {
            let path = base.dir.join(name).join(kind.index_file());
            if path.is_file() {
                let text = std::fs::read_to_string(&path)
                    .map_err(|e| ThemeError::Unreadable(format!("{}: {e}", path.display())))?;
                let origin = match base.origin {
                    Origin::User => fs_components_styles::Origin::User,
                    Origin::System => fs_components_styles::Origin::System,
                };
                return Ok(ThemeFile {
                    name: name.to_owned(),
                    origin,
                    text,
                });
            }
        }
        Err(ThemeError::NotFound(name.to_owned()))
    }
}

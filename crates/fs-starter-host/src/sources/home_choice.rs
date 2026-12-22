//! Which kind of home a module folder gets: decided ONCE, where a [`super::known::Known`] is made, from the `host` key of its catalog.
//!
//! A catalog with the key `host` is a sheet module served by the host program ([`HostedHome`]); every other folder is a
//! [`FolderHome`] (a module with its own `service`). The callers ask the home and never look at the key again.
//!
//! Pattern: Factory (the one choice; the two kinds behind [`ModuleHome`]).

use std::path::PathBuf;
use std::sync::Arc;

use super::catalog::{FolderCatalog, ModuleCatalog};
use super::home::{FolderHome, ModuleHome};
use super::host_need::HostNeed;
use super::host_package::HostPackage;
use super::hosted_home::{HostSeat, HostedHome};

/// The home of the module `module` in `folder`; `None` when the folder is not an absolute path.
pub(super) fn home_of(
    folder: PathBuf,
    module: &str,
    packaged: bool,
    seat: &HostSeat,
) -> Option<Arc<dyn ModuleHome>> {
    match host_need(&folder) {
        Some(need) => {
            let home = HostedHome::new(folder, module, packaged, need, seat.clone())?;
            Some(Arc::new(home))
        }
        None => Some(Arc::new(FolderHome::new(folder, packaged)?)),
    }
}

/// `None`: no key `host` (or no catalog that could hold one); `Some(Err)`: the key is there and holds no readable need.
fn host_need(folder: &std::path::Path) -> Option<Result<HostNeed, ()>> {
    let text = FolderCatalog(folder.to_owned())
        .text("commands.json")
        .ok()??;
    let doc: serde_json::Value = serde_json::from_str(&text).ok()?;
    let value = doc.get(HostPackage::STANDARD.key)?;
    Some(value.as_str().ok_or(()).and_then(HostNeed::parse))
}

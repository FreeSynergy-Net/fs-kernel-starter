//! The modules of the way `linked`: learned from the catalogs compiled in, not from folders.
//!
//! Pattern: Factory Method (a second way to make the registry view [`Modules`], over the same registry and rules).

use super::{Arc, ModuleCatalog, ModuleHome, Modules, Path, Refusal, SystemPackaged, SystemPlaces};
use crate::registry::Cause;
use crate::sources::home::CompiledHome;

impl Modules {
    /// The modules whose catalogs are compiled in (the way `linked`): the same registry reads each `commands.json` under the same
    /// rules as a bundled folder (the name is the key of the maker). A module without a readable one is refused and said.
    /// None of them has a folder, so the way `process` refuses them (`no-service`).
    pub(in crate::sources) fn compiled(
        places: &SystemPlaces,
        catalogs: impl Iterator<Item = (String, Arc<dyn ModuleCatalog>)>,
    ) -> Self {
        let mut me = Self::load_places(None, None, &SystemPackaged::in_places(places));
        for (name, catalog) in catalogs {
            let before = me.names();
            let added = match catalog.text("commands.json") {
                Ok(Some(text)) => me.registry.add_compiled(&text, &name),
                Ok(None) => Err(vec![Refusal::Unreadable(Cause::Commands)]),
                Err(why) => Err(vec![Refusal::Unreadable(cause_of(why))]),
            };
            let refused = added.err().map(|why| vec![(name.clone(), why)]);
            me.report(Path::new("linked"), Ok(refused.unwrap_or_default()));
            me.take(&before, |_| {
                Some(Arc::new(CompiledHome(Arc::clone(&catalog))) as Arc<dyn ModuleHome>)
            });
        }
        me
    }
}

/// The code a [`ModuleCatalog`] answers, as the cause of the refusal (the words of the careful read; anything else: not readable).
fn cause_of(why: &str) -> Cause {
    match why {
        "symlink" => Cause::Symlink,
        "too-large" => Cause::TooLarge,
        _ => Cause::ReadFailed,
    }
}

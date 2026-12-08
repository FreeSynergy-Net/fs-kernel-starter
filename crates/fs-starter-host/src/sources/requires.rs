//! What a window brings up BEFORE the service of its module: the modules the module `requires` (`catalog/commands.json`, see [`super::order`]),
//! the whole chain, each after the modules it needs. The ORDER is the one of `--check-system` (`order::plan`, the one sort); here only the
//! modules the chain of the window needs are taken from it, the others are not touched.
//!
//! What happens with them (`connect.rs`): each is opened by the program's link plan like the module itself and stands in the same table
//! ([`super::links`]); for a window nothing is ended by the host, a one-time run ends what it started, the last opened first. A need that is
//! `required: false` is not opened (the module works without it). A need that cannot be met from the catalogs (not installed, too old, cycle,
//! unreadable `requires`) is a notice of the window and a line on stderr (`module-requires-*`), never silent; a required need that is there
//! and cannot be opened stops the start.
//!
//! Pattern: Topological order (`order::plan`): the chain is cut out of the one sort.

use std::collections::{BTreeMap, BTreeSet};

use super::known::{Known, Modules};
use super::order::{self, Finding};

impl Modules {
    /// The modules `name` needs (its required needs, and theirs, and so on), each after the modules it needs, and the findings about
    /// them or about `name` ([`order::plan`] over all modules; the chain is cut out of its answer).
    #[must_use]
    pub fn needed_by(&self, name: &str) -> (Vec<&Known>, Vec<Finding>) {
        let planned = self.planned();
        let needs: BTreeMap<&str, &order::Planned> =
            planned.iter().map(|p| (p.name.as_str(), p)).collect();
        let mut chain: BTreeSet<&str> = BTreeSet::new();
        let mut open = vec![name];
        while let Some(module) = open.pop() {
            let Some(Ok(wanted)) = needs.get(module).map(|p| &p.needs) else {
                continue;
            };
            for need in wanted.iter().filter(|n| n.required) {
                if needs.contains_key(need.module.as_str()) && chain.insert(&need.module) {
                    open.push(&need.module);
                }
            }
        }
        // a cycle may lead back to the module itself: it is the window's own, not a need
        chain.remove(name);
        let plan = order::plan(&planned);
        let known = plan
            .sequence
            .iter()
            .filter(|n| chain.contains(n.as_str()))
            .filter_map(|n| self.find(n))
            .collect();
        let findings = self
            .outdated(plan.findings)
            .into_iter()
            .filter(|f| f.involves(|m| m == name || chain.contains(m)))
            .collect();
        (known, findings)
    }
}

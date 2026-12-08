//! The order a one-time run starts the modules in: a module after every module it `requires` (`catalog/commands.json`, the field `requires`:
//! `[ { "module": "person", "required": true, "at_least": "0.0.3" } ]`, ADR 0104 point 3), never the order of the names. Where nothing
//! forces an order the names decide (alphabetical), so the order is the same on every run.
//!
//! The sort is the one of `petgraph` (`tarjan_scc`: the groups of modules that need each other, deepest need first); nothing of it is
//! written here. A need that cannot be met is a finding with the modules named, never a silent skip: a cycle, a required module that is not
//! installed, one that is installed but older than `at_least` (or too old to be bound), a `requires` that cannot be read.
//!
//! Pattern: Topological order – a dependency graph is sorted so every module comes after the modules it needs, found cycles are reported.

use std::collections::BTreeMap;
use std::path::Path;

use fs_forms_run::Coded;
use petgraph::Graph;
use petgraph::algo::tarjan_scc;
use serde_json::Value;

use super::catalog::{FolderCatalog, ModuleCatalog};
use super::range::{Version, version};

/// One entry of `requires`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Need {
    /// The module needed.
    pub module: String,
    /// `false`: the module works without it (said, not red).
    pub required: bool,
    /// The lowest version of the needed module.
    pub at_least: Option<Version>,
}

/// A module of the run: its name, version and what it needs (the cause word when `requires` cannot be read).
#[derive(Clone, Debug)]
pub struct Planned {
    /// Name of the module.
    pub name: String,
    /// Its version.
    pub version: Version,
    /// What it needs.
    pub needs: Result<Vec<Need>, String>,
}

/// What stands in the way of a start in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Finding {
    /// Modules that need each other (all in one group).
    Cycle(Vec<String>),
    /// `module` needs `needs`, which is not installed.
    Missing {
        /// The module that needs.
        module: String,
        /// The module that is not there.
        needs: String,
        /// `false`: only said.
        required: bool,
    },
    /// `module` needs `needs` at least `at_least`; `have` is installed.
    TooOld {
        /// The module that needs.
        module: String,
        /// The module that is too old.
        needs: String,
        /// Installed version.
        have: Version,
        /// Wanted version.
        at_least: Version,
    },
    /// `module` needs `needs`, which is installed but has no `contract_version`: too old to be bound (set by `Modules::outdated`).
    Outdated {
        /// The module that needs.
        module: String,
        /// The module that is too old.
        needs: String,
        /// `false`: only said.
        required: bool,
    },
    /// The `requires` of `module` cannot be read.
    Unreadable {
        /// The module.
        module: String,
        /// The cause word.
        why: String,
    },
}

impl Finding {
    /// Red (the system is not in order) or yellow (an optional module is not there).
    #[must_use]
    pub fn is_red(&self) -> bool {
        !matches!(
            self,
            Self::Missing {
                required: false,
                ..
            } | Self::Outdated {
                required: false,
                ..
            }
        )
    }

    /// The line (`code key=value ...`) of `--check-system` and of the log of a window.
    #[must_use]
    pub fn line(&self) -> String {
        super::lines::line(&self.coded())
    }

    /// The same as a code with parameters: the notice a window shows for a need that cannot be met.
    #[must_use]
    pub fn coded(&self) -> Coded {
        match self {
            Self::Cycle(modules) => Coded::new("module-requires-cycle")
                .with("modules", format!("{:?}", modules.join(","))),
            Self::Missing {
                module,
                needs,
                required,
            } => Coded::new("module-requires-missing")
                .with("module", module.as_str())
                .with("needs", needs.as_str())
                .with("required", required.to_string()),
            Self::TooOld {
                module,
                needs,
                have,
                at_least,
            } => Coded::new("module-requires-too-old")
                .with("module", module.as_str())
                .with("needs", needs.as_str())
                .with("have", have.to_string())
                .with("at_least", at_least.to_string()),
            Self::Outdated {
                module,
                needs,
                required,
            } => Coded::new("module-requires-too-old")
                .with("module", module.as_str())
                .with("needs", needs.as_str())
                .with("required", required.to_string())
                .with("package", format!("fs-module-{needs}"))
                .with("action", "update"),
            Self::Unreadable { module, why } => Coded::new("module-requires-unreadable")
                .with("module", module.as_str())
                .with("why", format!("{why:?}")),
        }
    }

    /// Whether the finding is about a module for which `is_in` says yes (a cycle: any member).
    pub fn involves(&self, is_in: impl Fn(&str) -> bool) -> bool {
        match self {
            Self::Cycle(modules) => modules.iter().any(|m| is_in(m)),
            Self::Missing { module, .. }
            | Self::TooOld { module, .. }
            | Self::Outdated { module, .. }
            | Self::Unreadable { module, .. } => is_in(module),
        }
    }
}

/// The start order and what was found on the way.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Order {
    /// Module names, a module after the modules it needs; the members of a cycle in the place of their group, by name.
    pub sequence: Vec<String>,
    /// Everything that was found (cycles first, then by module).
    pub findings: Vec<Finding>,
}

/// Read the field `requires` of a `commands.json` text. No field: no needs.
///
/// # Errors
/// A cause word: `json`, `requires`, `requires-module`, `requires-required`, `requires-at-least`.
pub fn parse_needs(text: &str) -> Result<Vec<Need>, &'static str> {
    let doc: Value = serde_json::from_str(text).map_err(|_| "json")?;
    let Some(list) = doc.get("requires") else {
        return Ok(Vec::new());
    };
    let list = list.as_array().ok_or("requires")?;
    list.iter()
        .map(|n| {
            let module = n
                .get("module")
                .and_then(Value::as_str)
                .ok_or("requires-module")?;
            let required = match n.get("required") {
                None => true,
                Some(v) => v.as_bool().ok_or("requires-required")?,
            };
            let at_least = match n.get("at_least") {
                None => None,
                Some(v) => Some(
                    version(v.as_str().ok_or("requires-at-least")?)
                        .map_err(|_| "requires-at-least")?,
                ),
            };
            Ok(Need {
                module: module.to_owned(),
                required,
                at_least,
            })
        })
        .collect()
}

/// The needs of the module in `folder` (`catalog/commands.json`, read the careful way).
///
/// # Errors
/// A cause word of [`parse_needs`] or of the careful read (`symlink`, `too-large`, `read-failed`).
pub fn read_needs(folder: &Path) -> Result<Vec<Need>, &'static str> {
    needs_in(&FolderCatalog(folder.to_path_buf()))
}

/// [`read_needs`] of any catalog.
pub(super) fn needs_in(catalog: &dyn ModuleCatalog) -> Result<Vec<Need>, &'static str> {
    catalog
        .text("commands.json")?
        .map_or_else(|| Ok(Vec::new()), |t| parse_needs(&t))
}

/// Sort `items`: every module after the modules it needs, the names deciding where nothing else does.
#[must_use]
pub fn plan(items: &[Planned]) -> Order {
    let by_name: BTreeMap<&str, &Planned> = items.iter().map(|p| (p.name.as_str(), p)).collect();
    let mut graph: Graph<&str, ()> = Graph::new();
    // nodes by name; the edges of a module are added from the last name to the first (petgraph walks the edges of a node newest first)
    let nodes: BTreeMap<&str, _> = by_name.keys().map(|n| (*n, graph.add_node(*n))).collect();
    let mut findings = Vec::new();
    for (name, p) in &by_name {
        let needs = match &p.needs {
            Ok(n) => n,
            Err(why) => {
                findings.push(Finding::Unreadable {
                    module: (*name).to_owned(),
                    why: why.clone(),
                });
                continue;
            }
        };
        let mut sorted: Vec<&Need> = needs.iter().collect();
        sorted.sort_by(|a, b| b.module.cmp(&a.module));
        for n in sorted {
            match by_name.get(n.module.as_str()) {
                None => findings.push(Finding::Missing {
                    module: (*name).to_owned(),
                    needs: n.module.clone(),
                    required: n.required,
                }),
                Some(have) => {
                    if let Some(at) = n.at_least.as_ref().filter(|a| have.version < **a) {
                        findings.push(Finding::TooOld {
                            module: (*name).to_owned(),
                            needs: n.module.clone(),
                            have: have.version.clone(),
                            at_least: at.clone(),
                        });
                    }
                    graph.update_edge(nodes[name], nodes[n.module.as_str()], ());
                }
            }
        }
    }
    let mut sequence = Vec::new();
    let mut cycles = Vec::new();
    // reverse topological: a group comes after the groups it needs
    for mut group in tarjan_scc(&graph) {
        let mut names: Vec<String> = group.drain(..).map(|i| graph[i].to_owned()).collect();
        names.sort();
        let alone = names.len() == 1
            && !graph.contains_edge(nodes[names[0].as_str()], nodes[names[0].as_str()]);
        if !alone {
            cycles.push(Finding::Cycle(names.clone()));
        }
        sequence.extend(names);
    }
    cycles.append(&mut findings);
    Order {
        sequence,
        findings: cycles,
    }
}

#[cfg(test)]
#[path = "order_tests.rs"]
mod tests;

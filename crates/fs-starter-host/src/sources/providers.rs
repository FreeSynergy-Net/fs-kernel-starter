//! The window over several modules: the sources of a description grouped by module, one provider of records per group, and the one
//! [`Records`] of the window made from what they gave. Nothing is joined and nothing is routed here: that is `CompositeRecords`.
//!
//! One module that is not there is the problem of ITS sources only; the window fails as before only when every group failed, with
//! the error of a module it requires. A recommended module that is not installed is never the error of the window.
//!
//! Pattern: Strategy (a declared module, a recommended one that is not installed, the settings of the host, a module that is not
//! declared) + Builder of the Composite.

use std::path::Path;
use std::sync::Arc;

use fs_components_form::page_scope::NoScope;
use fs_forms_run::{
    Coded, CompositeRecords, Records, RecordsPart, SETTINGS_CONTRACT, SourceId, Want,
};

use super::admission::{ModuleName, Need, Pass};
use super::entries::Wanted;
use super::known_versions::TOO_OLD;
use super::outdated::OUTDATED;
use super::service::{ANSWER, UNREACHABLE};
use super::settings::SettingsHost;
use super::starter::{StarterSources, line};
use super::watch::Identity;

/// The code of a source whose module the description does not declare.
pub(super) const NOT_DECLARED: &str = "host-notice-source-module-not-declared";

/// The code of a source whose recommended module is not installed.
pub(super) const NOT_INSTALLED: &str = "host-notice-module-not-installed";

/// Where the records of the sources of ONE module come from.
///
/// Pattern: Strategy.
trait Provider {
    /// Whether this build has a way to every part this provider would open; nothing is opened.
    fn reachable(&self) -> Result<(), Coded> {
        Ok(())
    }

    /// The records, or why there are none.
    fn connect(&self, me: &Identity) -> Result<Arc<dyn Records>, Coded>;

    /// Why there are none, as the window of the other modules keeps it.
    fn problem(&self, module: &ModuleName, why: &Coded) -> Coded {
        stable(module, why)
    }
}

/// A declared module: its own connection, through the same door as the single one.
struct FromModule<'a> {
    sources: &'a StarterSources,
    wants: Vec<Want>,
    range: String,
}

impl Provider for FromModule<'_> {
    fn reachable(&self) -> Result<(), Coded> {
        self.sources.plan_reaches(&self.range)
    }

    fn connect(&self, me: &Identity) -> Result<Arc<dyn Records>, Coded> {
        let wanted: Vec<Wanted> = self
            .wants
            .iter()
            .map(|w| Wanted {
                n: w.n,
                data_type: w.data_type.clone(),
                // nothing is chosen yet: a source that follows a choice starts in the scope that makes of it (`Want::scoped`)
                scope: w.scoped(&NoScope).scope,
                forms: w.forms.clone(),
            })
            .collect();
        let say = |line| eprintln!("{line}");
        self.sources
            .connect_with(&self.range, &wanted, self.wants.clone(), me.clone(), say)
            .map(|held| Arc::new(held) as Arc<dyn Records>)
    }
}

/// The contract the host answers itself (`settings`): no module, no socket of its own.
struct FromHost<'a> {
    host: &'a SettingsHost,
    range: String,
}

impl Provider for FromHost<'_> {
    fn connect(&self, _: &Identity) -> Result<Arc<dyn Records>, Coded> {
        self.host.connect(&self.range, None, Path::new(""))
    }
}

/// A module the description does not declare: never looked up, never started, never connected.
struct NotDeclared {
    module: ModuleName,
}

impl Provider for NotDeclared {
    fn connect(&self, _: &Identity) -> Result<Arc<dyn Records>, Coded> {
        let code = Coded::new(NOT_DECLARED).with("contract", self.module.as_str());
        eprintln!("fs-starter: {}", line(&code));
        Err(code)
    }
}

/// A recommended module that is not installed: nothing is looked for, fetched, installed or started. The notice names the package
/// a person may install from the catalog.
struct NotInstalled {
    module: ModuleName,
}

impl Provider for NotInstalled {
    fn connect(&self, _: &Identity) -> Result<Arc<dyn Records>, Coded> {
        let module = self.module.as_str();
        let code = Coded::new(NOT_INSTALLED)
            .with("contract", module)
            .with("package", format!("fs-module-{module}"))
            .with("action", "install");
        eprintln!("fs-starter: {}", line(&code));
        Err(code)
    }

    /// Every word of it is the host's own: it is kept whole.
    fn problem(&self, _: &ModuleName, why: &Coded) -> Coded {
        why.clone()
    }
}

/// The sources of one module of the description and who provides them.
struct Group<'a> {
    module: ModuleName,
    numbers: Vec<SourceId>,
    need: Need,
    provider: Box<dyn Provider + 'a>,
}

impl StarterSources {
    /// The wants by module, in the order the modules first appear; each group gets its provider (the ONE place that picks it).
    fn groups(&self, wants: &[Want]) -> Vec<Group<'_>> {
        let mut by_module: Vec<(ModuleName, Vec<Want>)> = Vec::new();
        for want in wants {
            let module = ModuleName::of_range(&want.range);
            match by_module.iter_mut().find(|(m, _)| *m == module) {
                Some((_, of_it)) => of_it.push(want.clone()),
                None => by_module.push((module, vec![want.clone()])),
            }
        }
        let first = by_module.first().map(|(m, _)| m.clone());
        by_module
            .into_iter()
            .map(|(module, wants)| {
                let numbers = wants.iter().map(|w| SourceId::from_layout(w.n)).collect();
                let range = wants[0].range.clone();
                // `first` is there whenever a group is
                let first = first.as_ref().unwrap_or(&module);
                let (need, provider): (Need, Box<dyn Provider + '_>) =
                    match self.pass(&range, &module, first) {
                        Pass::Host(host) => (Need::Required, Box::new(FromHost { host, range })),
                        Pass::Module(need @ Need::Recommended)
                            if self.modules.absent(module.as_str()) =>
                        {
                            let module = module.clone();
                            (need, Box::new(NotInstalled { module }))
                        }
                        Pass::Module(need) => (
                            need,
                            Box::new(FromModule {
                                sources: self,
                                wants,
                                range,
                            }),
                        ),
                        Pass::Refused => (
                            Need::Required,
                            Box::new(NotDeclared {
                                module: module.clone(),
                            }),
                        ),
                    };
                Group {
                    module,
                    numbers,
                    need,
                    provider,
                }
            })
            .collect()
    }

    /// Whether the link plan reaches every part of every module this window would connect to; nothing is opened.
    ///
    /// # Errors
    /// `no-link-way` for the first part that has none.
    pub(crate) fn plan_reaches_all(&self, wants: &[Want]) -> Result<(), Coded> {
        self.groups(wants)
            .iter()
            // the settings are the host's own (`settings_of` of the host asks the plan for their service)
            .filter(|g| g.module.as_str() != SETTINGS_CONTRACT)
            .try_for_each(|g| g.provider.reachable())
    }

    /// The records of a window on `wants`: one part per module, as one [`Records`].
    ///
    /// # Errors
    /// `host-notice-source-unknown` (no source), `no-link-way` (before anything is opened), the code of the first required module
    /// when EVERY module failed, `host-notice-source-twice`.
    pub(super) fn window_of(
        &self,
        wants: &[Want],
        me: &Identity,
    ) -> Result<Arc<dyn Records>, Coded> {
        self.plan_reaches_all(wants)
            .inspect_err(|code| eprintln!("fs-starter: {}", line(code)))?;
        let mut got: Vec<_> = self
            .groups(wants)
            .into_iter()
            .map(|g| {
                let records = g.provider.connect(me);
                (g, records)
            })
            .collect();
        if got.is_empty() {
            return Err(Coded::new("host-notice-source-unknown"));
        }
        // one module alone, or none that is there: the answer of the first one the window requires, as for a window of one module
        if (got.len() == 1 || got.iter().all(|(_, records)| records.is_err()))
            && let Some(at) = got.iter().position(|(g, _)| g.need == Need::Required)
        {
            let (group, records) = got.swap_remove(at);
            return self.told(group.module.as_str(), records);
        }
        let parts = got
            .into_iter()
            .map(|(group, records)| match records {
                Ok(records) => RecordsPart::new(group.numbers, records),
                Err(why) => {
                    let why = group.provider.problem(&group.module, &why);
                    RecordsPart::failed(group.numbers, why)
                }
            })
            .collect();
        CompositeRecords::new(parts).map(|all| Arc::new(all) as Arc<dyn Records>)
    }
}

/// Why a module is missing, as the window of the others keeps it: a code of the host's own closed list and the name of the module,
/// never the raw cause, a reason or a text of a service (those were said on stderr when it failed).
fn stable(module: &ModuleName, why: &Coded) -> Coded {
    const OWN: [&str; 8] = [
        NOT_DECLARED,
        TOO_OLD,
        OUTDATED,
        UNREACHABLE,
        ANSWER,
        "host-notice-data-contract",
        "host-notice-data-no-socket",
        "host-notice-source-unknown",
    ];
    let code = OWN
        .into_iter()
        .find(|own| why.code == *own)
        .unwrap_or(UNREACHABLE);
    Coded::new(code).with("contract", module.as_str())
}

#[cfg(test)]
#[path = "providers_tests.rs"]
mod tests;

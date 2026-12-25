//! The `Catalog` port over the registry of `--list-commands`: the declared commands of the installed modules (bundled folder and system
//! folder, the same loaders), each with its kind, effect, audience, parameters and the fields declared `secret`.
//!
//! The registry knows ids, modules and `access`; `human_only` / `seat_only`, the kind and the parameters come from the SAME file
//! (`catalog/commands.json`) through the reader of the contract (`sources::declared::read_commands`). Read at every `commands()` call (a module
//! installed later shows at once); a set that is refused is left out (fail closed: what is not read is not offered).
//!
//! Pattern: Adapter (registry + contract reader in, `CommandSpec`s out) behind the port `Catalog`.

use std::path::PathBuf;

use fs_connection_mcp::{
    Audience, Catalog, CommandKey, CommandSpec, Effect, FieldName, ObjectKind, ParamKind,
    ParamName, ParamSpec, TextName,
};
use fs_kernel_interfaces::forms::Art;
use fs_kernel_module::{Access, DeclaredCommand, ParamKind as Declared};
use fs_kernel_types::CheckedName as _;
use fs_starter::SystemPlaces;
use semver::Version;

use crate::registry::{Registry, SystemPackaged};
use crate::sources::declared::{read_commands, read_entries};
use fs_connection_mcp::SecretNames;
use fs_connection_mcp::{Route, RouteTable};

/// The word of a parameter type that marks a secret field (the basic type `secret`).
const SECRET: &str = "secret";

/// The declared commands of the installed modules as the bridge's catalog.
pub struct DeclaredCatalog {
    bundled: Option<PathBuf>,
    system: Option<PathBuf>,
    places: SystemPlaces,
    secrets: SecretNames,
    routes: RouteTable,
}

impl DeclaredCatalog {
    /// The folders of `--list-commands` without a flag: `modules/` next to the binary and the system folder of `places`.
    #[must_use]
    pub fn standard(places: &SystemPlaces, secrets: SecretNames) -> Self {
        let system = places.modules();
        let bundled = fs_kernel_trusted_path::bundled_modules_dir().filter(|b| {
            !system
                .as_deref()
                .is_some_and(|s| crate::registry::is_same_folder(b, s))
        });
        Self::over(bundled, system, places.clone(), secrets)
    }

    /// Named folders (tests): `bundled` is read as bundled, `system` as packages the system accepts.
    #[must_use]
    pub fn over(
        bundled: Option<PathBuf>,
        system: Option<PathBuf>,
        places: SystemPlaces,
        secrets: SecretNames,
    ) -> Self {
        Self {
            bundled,
            system,
            places,
            secrets,
            routes: RouteTable::new(),
        }
    }

    /// The same catalog that also fills `routes` (the module and form of each read command, for the seat link).
    #[must_use]
    pub fn with_routes(mut self, routes: RouteTable) -> Self {
        self.routes = routes;
        self
    }

    fn registry(&self) -> Registry {
        let mut registry = Registry::new();
        // a folder that cannot be read or a set that is refused is not offered; the answer of `--list-commands` says why, this never guesses
        if let Some(dir) = &self.bundled {
            let _refused = registry.load_bundled(dir);
        }
        if let Some(dir) = &self.system {
            let _refused = registry.load_packages(dir, &SystemPackaged::in_places(&self.places));
        }
        registry
    }

    fn declared_in(&self, module: &str) -> Vec<DeclaredCommand> {
        [self.bundled.as_deref(), self.system.as_deref()]
            .into_iter()
            .flatten()
            .map(|root| root.join(module))
            .find_map(|folder| read_commands(&folder).ok().filter(|d| !d.is_empty()))
            .unwrap_or_default()
    }

    /// The read command is answered from the form whose `type` is the kind the command is for (`object`); no such form, no route (fail closed).
    fn route(&self, module: &str, key: &CommandKey, declared: &DeclaredCommand) {
        let Some(object) = declared.object.as_deref() else {
            return;
        };
        let found = [self.bundled.as_deref(), self.system.as_deref()]
            .into_iter()
            .flatten()
            .map(|root| root.join(module))
            .find_map(|folder| read_entries(&folder).ok().filter(|e| !e.is_empty()));
        let form = found.iter().flatten().find(|e| e.data_type == object);
        if let Some(e) = form {
            let f = &e.form.form;
            let version = Version::new(u64::from(f.major), u64::from(f.minor), 0);
            self.routes.declare(
                key,
                Route {
                    module: module.to_owned(),
                    form: fs_kernel_interfaces::forms::key(&f.name, &version),
                },
            );
        }
    }

    fn spec_of(&self, module: &str, declared: &DeclaredCommand) -> Option<CommandSpec> {
        let key = CommandKey::parse(declared.key.as_str()).ok()?;
        let kind = kind_of(module, key.as_str())?;
        let help = declared
            .label
            .as_deref()
            .and_then(|l| TextName::parse(l).ok())
            .or_else(|| TextName::parse(&format!("mcp.help.{}", key.as_str())).ok())?;
        // closed on doubt: anything but a declared read is a write, anything people-only or seat-only is not for an AI
        let effect = match declared.access {
            Some(Access::Read) => Effect::Read,
            _ => Effect::Write,
        };
        let audience = if declared.human_only || declared.seat_only {
            Audience::PeopleOnly
        } else {
            Audience::Everyone
        };
        if effect == Effect::Read && audience == Audience::Everyone {
            self.route(module, &key, declared);
        }
        let mut spec = CommandSpec::new(key.clone(), kind, effect, audience, help);
        for p in &declared.params {
            let Ok(name) = ParamName::parse(&p.name) else {
                continue;
            };
            if let (true, Ok(field)) = (
                matches!(&p.kind, Some(Declared::Other(w)) if w == SECRET),
                FieldName::parse(&p.name),
            ) {
                self.secrets.declare(&key, field);
            }
            spec = spec.with_param(ParamSpec::new(name, param_kind(p.kind.as_ref())));
        }
        Some(spec)
    }
}

/// The kind a command works on: the word before the first dot of its key; a module named `vault` is the kind `vault` whatever its keys say.
fn kind_of(module: &str, key: &str) -> Option<ObjectKind> {
    let word = if module == "vault" {
        "vault"
    } else {
        key.split('.').next().unwrap_or(module)
    };
    ObjectKind::parse(word).ok()
}

fn param_kind(declared: Option<&Declared>) -> ParamKind {
    match declared {
        Some(Declared::Art(Art::Flag)) => ParamKind::Flag,
        Some(Declared::Art(Art::Number)) => ParamKind::Number,
        _ => ParamKind::Text,
    }
}

impl Catalog for DeclaredCatalog {
    fn commands(&self) -> Vec<CommandSpec> {
        let registry = self.registry();
        let mut modules: Vec<&str> = registry
            .entries()
            .iter()
            .filter(|e| e.key.is_some())
            .map(|e| e.module.as_str())
            .collect();
        modules.dedup();
        let mut all = Vec::new();
        for module in modules {
            let in_registry: Vec<&str> = registry
                .entries()
                .iter()
                .filter(|e| e.module == module)
                .filter_map(|e| e.key.as_deref())
                .collect();
            for declared in self.declared_in(module) {
                // only what the registry accepted is offered (a refused set is not in it)
                if in_registry.contains(&declared.key.as_str()) {
                    all.extend(self.spec_of(module, &declared));
                }
            }
        }
        all
    }
}

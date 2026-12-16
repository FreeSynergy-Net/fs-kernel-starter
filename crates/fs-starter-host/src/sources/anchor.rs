//! What the first start of the person needs from the sources: whether a module is installed, how many records a form of it holds, and
//! which modules a first start may start, and the records of a module asked for by its name. The reads and calls go the roads every read of the host goes (`read_probe`, `invoke`).
//!
//! Pattern: Facade (four small questions over the sources; the decisions are in `first_start`).

use std::sync::Arc;

use fs_forms_run::{Coded, Records};

use super::declared;
use super::entries::select;
use super::starter::StarterSources;

impl StarterSources {
    /// Whether the registry knows `module` (installed or linked).
    #[must_use]
    pub(crate) fn knows(&self, module: &str) -> bool {
        self.modules.find(module).is_some()
    }

    /// How many records the form `form` of `module` holds. The service is started if it is not up (it stays up: a window keeps what
    /// it started), and nothing is written.
    ///
    /// # Errors
    /// `host-notice-source-unknown`, `host-notice-data-contract` (the forms cannot be read, or the module declares no such form),
    /// else the codes of the connection.
    pub(crate) fn count_records(&self, module: &str, form: &str) -> Result<usize, Coded> {
        let known = self
            .modules
            .find(module)
            .ok_or_else(|| Coded::new("host-notice-source-unknown").with("contract", module))?;
        let contract = |why: &str| {
            Coded::new("host-notice-data-contract")
                .with("contract", module)
                .with("cause", why)
        };
        let entries = declared::entries_in(known.catalog().as_ref()).map_err(contract)?;
        let wires: Vec<_> = select(&entries, &[])
            .wires
            .into_iter()
            .filter(|w| w.form.form.name == form)
            .collect();
        if wires.is_empty() {
            return Err(contract("form-not-declared"));
        }
        let (records, _) = self.read_probe(known, &wires)?;
        records
            .forms
            .iter()
            .find(|f| f.declared.form.name == form)
            .map(|f| f.rows.len())
            // a form the service had nothing for yet (`not-ready`) is its refusal, as before
            .ok_or_else(|| {
                records
                    .problems
                    .first()
                    .map_or_else(|| contract("form-not-read"), |(_, c)| c.clone())
            })
    }

    /// The records of `module`, asked for by its name: the need (`name@=<contract_version>`) is derived HERE, from the contract version
    /// the module itself declares, in this one place (a caller never writes a need for a module it only knows by name). The lines of the
    /// hold go to `say`.
    ///
    /// # Errors
    /// `host-notice-source-unknown` (no such module), else the codes of [`Self::connect_saying`].
    pub(crate) fn connect_module_saying(
        &self,
        module: &str,
        say: impl Fn(String) + Send + 'static,
    ) -> Result<Arc<dyn Records>, Coded> {
        let known = self
            .modules
            .find(module)
            .ok_or_else(|| Coded::new("host-notice-source-unknown").with("contract", module))?;
        self.connect_saying(&format!("{module}@={}", known.contract_version), say)
    }

    /// The names of the installed modules in the order they may be started (a module after the ones it requires).
    #[must_use]
    pub(crate) fn start_order_names(&self) -> Vec<String> {
        self.modules
            .start_order()
            .0
            .into_iter()
            .map(|k| k.name.clone())
            .collect()
    }
}

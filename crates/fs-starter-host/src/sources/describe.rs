//! What a read of a module gets besides its rows from the package of the module: the description of the data type of each form
//! (`catalog/types.bin`) and the words (`catalog/texts/`). The ONE step for both roads of the host (a real module and `--sample-data`),
//! so a head says the same words on both and no second source of the words exists.
//!
//! Pattern: Decorator – the records of a read are decorated with the package files of their module (the files come from the [`ModuleCatalog`] of the module).

use std::sync::Arc;

use fs_components_mf2::DateData;
use fs_forms_run::{Coded, FormRecords};

use super::catalog::ModuleCatalog;
use super::types;

/// `records` decorated with the description of the types and the words of the module `name`; a module without them is left as it is.
///
/// # Errors
/// `host-notice-data-contract` (cause `types-<cause>`) for a `types.bin` that cannot be used.
pub(super) fn describe(
    catalog: &dyn ModuleCatalog,
    name: &str,
    records: &mut FormRecords,
    dates: &Arc<dyn DateData>,
) -> Result<(), Coded> {
    match catalog.types() {
        Ok(Some(registry)) => types::attach(records, &registry),
        Ok(None) => {}
        Err(b) => {
            return Err(Coded::new("host-notice-data-contract")
                .with("contract", name)
                .with("cause", format!("types-{}", b.cause))
                .with("reason", b.reason));
        }
    }
    records.module_words = catalog.words(name, dates);
    Ok(())
}

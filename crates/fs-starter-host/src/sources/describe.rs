//! What a read of a module gets besides its rows from the package of the module: the description of the data type of each form
//! (`catalog/types.bin`) and the words (`catalog/texts/`). The ONE step for both roads of the host (a real module and `--sample-data`),
//! so a head says the same words on both and no second source of the words exists.
//!
//! Pattern: Decorator – the records of a read are decorated with the package files of their module (readers: `types::read`, `PackedWords::of`).

use fs_forms_run::{Coded, FormRecords};

use super::known::Known;
use super::{types, words};

/// `records` decorated with the description of the types and the words of the module `known`; a module without them is left as it is.
///
/// # Errors
/// `host-notice-data-contract` (cause `types-<cause>`) for a `types.bin` that cannot be used.
pub(super) fn describe(known: &Known, records: &mut FormRecords) -> Result<(), Coded> {
    match types::read(&known.folder) {
        Ok(Some(registry)) => types::attach(records, &registry),
        Ok(None) => {}
        Err(b) => {
            return Err(Coded::new("host-notice-data-contract")
                .with("contract", known.name.clone())
                .with("cause", format!("types-{}", b.cause))
                .with("reason", b.reason));
        }
    }
    records.module_words = words::PackedWords::of(&known.folder, &known.name);
    Ok(())
}

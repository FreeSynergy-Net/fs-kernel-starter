//! The request of the first window of a window start: the form `me@1.0` of the module person over the person records the starter
//! holds, with [`MeOutcome`] as the observer. Nothing here confirms the form: the person presses it in the window.
//!
//! Pattern: Factory (builds the `FirstAct` of forms; the sequencing and the window are forms' own).

use std::sync::Arc;

use fs_forms_bind::FormRef;
use fs_forms_run::{Coded, FirstAct, OpenModuleForm, Records};
use fs_kernel_types::{CheckedName, ProviderName};

use super::names::{ME_FORM_REF, PERSON_MODULE, code};
use super::window_outcome::MeOutcome;

/// The first act: the form `me` over `records`; `outcome` hears how it ended.
///
/// # Errors
/// `first-start-window-name` or the code of a form reference that does not parse (both are names of this crate, so a build fact).
pub(super) fn me_act(
    records: Arc<dyn Records>,
    outcome: Arc<MeOutcome>,
) -> Result<FirstAct, Coded> {
    let provider = ProviderName::parse(PERSON_MODULE)
        .map_err(|_| Coded::new(code::WINDOW_NAME).with("name", PERSON_MODULE))?;
    let form = FormRef::parse(ME_FORM_REF).map_err(|bad| {
        bad.params
            .into_iter()
            .fold(Coded::new(bad.code), |coded, (key, value)| {
                coded.with(&key, value)
            })
    })?;
    Ok(FirstAct::new(
        records,
        OpenModuleForm::new(provider, form, outcome),
    ))
}

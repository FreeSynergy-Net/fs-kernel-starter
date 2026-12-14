//! The real question of a window start: open the form `me` of the module person in a window of its own and let the person decide
//! there. It asks ONCE per object (so once per run); what the window answers is told to [`MeOutcome`]. Nothing here confirms: the
//! API of the owner has no confirm, and the person presses it in the window.
//!
//! Pattern: Command + Observer (this object TELLS the owner "open this form"; the observer hears how it ended).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fs_forms_bind::FormRef;
use fs_forms_run::{Coded, OpenModuleForm, WindowOwner};
use fs_types::{CheckedName, ProviderName};

use super::names::{ME_FORM_REF, PERSON_MODULE, code};
use super::outcome::Outcome;
use super::report::Report;
use super::waiting::Waiting;
use super::window_outcome::MeOutcome;

/// The question of a window start, asked through the owner of the windows.
pub struct MeWindow {
    owner: Arc<dyn WindowOwner>,
    outcome: Arc<MeOutcome>,
    opened: AtomicBool,
}

impl MeWindow {
    /// A question over `owner`; after a confirm `waiting` starts, findings go to `report`.
    #[must_use]
    pub fn new(
        owner: Arc<dyn WindowOwner>,
        waiting: Arc<dyn Waiting + Send + Sync>,
        report: Arc<dyn Report>,
    ) -> Self {
        Self {
            owner,
            outcome: Arc::new(MeOutcome::new(waiting, report)),
            opened: AtomicBool::new(false),
        }
    }

    /// Open the window (the first call only; a later call opens nothing and says the same). A form that cannot be opened is a coded
    /// yellow line, never an error of the window start.
    #[must_use]
    pub fn open(&self) -> Outcome {
        if self.opened.swap(true, Ordering::SeqCst) {
            return Outcome::Opened;
        }
        let request = match self.request() {
            Ok(request) => request,
            Err(code) => return Outcome::Unasked(code),
        };
        match self.owner.open_module_form(request) {
            Ok(_) => Outcome::Opened,
            Err(code) => Outcome::Unasked(code),
        }
    }

    fn request(&self) -> Result<OpenModuleForm, Coded> {
        let provider = ProviderName::parse(PERSON_MODULE)
            .map_err(|_| Coded::new(code::WINDOW_NAME).with("name", PERSON_MODULE))?;
        let form = FormRef::parse(ME_FORM_REF).map_err(|bad| {
            bad.params
                .into_iter()
                .fold(Coded::new(bad.code), |coded, (key, value)| {
                    coded.with(&key, value)
                })
        })?;
        Ok(OpenModuleForm::new(provider, form, self.outcome.clone()))
    }
}

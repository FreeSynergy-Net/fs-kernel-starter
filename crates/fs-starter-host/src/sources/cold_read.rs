//! The first read of a module on a COLD first start: the service listens, but answers its first question (`hello`) only after it made
//! its database. The read is asked again by the wait of [`super::cold_wait`] until its bound (data), never given up on the first try.
//!
//! Pattern: Adapter (the read job of `service::fetch` as the probe of a [`Waiting`]).

use fs_forms_run::Coded;

use super::cold_wait::{ColdStart, Growing, RealStopwatch, Waiting};
use super::entries::Wire;
use super::fetched::Fetched;
use super::known::Known;
use super::part::Part;
use super::service;
use super::starter::StarterSources;

impl StarterSources {
    /// [`service::fetch`], asked again while the module is still making itself ready (the refusal `hello`, see
    /// [`service::is_not_ready_yet`]). Any other refusal is passed on at once.
    ///
    /// # Errors
    /// The codes of [`service::fetch`]; after the bound the last refusal of the first question.
    pub(super) fn fetch_when_ready(
        &self,
        part: &Part,
        known: &Known,
        catalog: &dyn super::catalog::ModuleCatalog,
        wires: &[Wire],
    ) -> Result<Fetched, Coded> {
        let mut cold = ColdStart::shipped();
        cold.answer = self.limits.answer;
        let wait = Growing::of(&cold, RealStopwatch::default());
        let mut last = None;
        let mut done = None;
        wait.until(
            &mut || match service::fetch(part, known, catalog, wires, &self.limits) {
                Err(code) if service::is_not_ready_yet(&code) => {
                    last = Some(code);
                    false
                }
                other => {
                    done = Some(other);
                    true
                }
            },
        );
        done.unwrap_or_else(|| Err(last.unwrap_or_else(|| Coded::new(service::UNREACHABLE))))
    }
}

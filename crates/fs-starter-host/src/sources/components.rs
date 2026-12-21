//! The components registry of the starter: the ONE place the composition root decides which components the windows draw with.
//!
//! The default is every component this build links (`Components::standard()`, set in [`StarterSources::new`]); a host with another set
//! hands its own handle in. `Sources::components()` (`connect.rs`) gives it to fs-forms-run, which keeps it per window; nothing is global.
//!
//! Pattern: Registry handle (the handle of fs-forms-run) – the root owns it and lends a clone to the port.

use super::starter::StarterSources;
use fs_forms_run::Components;

impl StarterSources {
    /// The sources with another set of components than the standard one (a host that links fewer, or a test that draws none).
    #[must_use]
    pub fn with_components(mut self, components: Components) -> Self {
        self.components = components;
        self
    }
}

//! One page of a form the window does not show, for the options of a command parameter with a `source` (`Writer::page`): read now,
//! over the handle of the window, with the borders of every other read (`pages.rs`). Only a form the module declares is asked; the
//! scope goes to the module as it is, and the module's own rights decide what it answers.
//!
//! Pattern: Adapter - the port `fs_forms_run::Writer::page` on `FormSource.page`.

use fs_forms_bind::ModuleForm;
use fs_forms_run::{Coded, FormRow};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::Job;

use super::answer::Limits;
use super::declared;
use super::entries::{Entry, Wire};
use super::pages::read_pages;
use super::part::Part;
use super::starter::StarterSources;

/// `name@major.minor[.patch]`.
fn asked(form: &str) -> Option<(&str, u32, u32)> {
    let (name, version) = form.split_once('@')?;
    let mut parts = version.split('.').map(|p| p.parse::<u32>().ok());
    Some((name, parts.next()??, parts.next()??))
}

/// The form to read: the entry that serves `form` (same major, minor not older). A module declares one form for several data types
/// (`rows` of lanes and of tasks) and the scope decides which come, so the channels of all of them are mapped.
fn serving(entries: &[Entry], form: &str) -> Option<ModuleForm> {
    let (name, major, minor) = asked(form)?;
    let mut fit = entries
        .iter()
        .map(|e| &e.form)
        .filter(|f| f.form.name == name && f.form.major == major && f.form.minor >= minor);
    let mut one = fit.next()?.clone();
    for other in fit {
        for (channel, fields) in &other.map {
            match one.map.iter_mut().find(|(c, _)| c == channel) {
                Some((_, have)) => {
                    let new: Vec<_> = fields
                        .iter()
                        .filter(|f| !have.contains(f))
                        .cloned()
                        .collect();
                    have.extend(new);
                }
                None => one.map.push((channel.clone(), fields.clone())),
            }
        }
    }
    Some(one)
}

pub(super) fn job(module: String, wire: Wire, limits: Limits) -> Job<Result<Vec<FormRow>, Coded>> {
    Box::new(move |client| {
        Box::pin(async move {
            let client: form_source::Client = capnp::capability::FromClientHook::new(client.hook);
            Ok(read_pages(&client, &module, &[wire], &limits)
                .await
                .map(|read| read.forms.into_iter().flat_map(|f| f.rows).collect()))
        })
    })
}

impl StarterSources {
    /// The rows of the form `form` of `module` in `scope`.
    ///
    /// # Errors
    /// `form-source-unknown-form` (not declared, nothing is asked), the refusal of the service, else the codes of the connection.
    pub(super) fn read_choices(
        &self,
        part: &Part,
        module: &str,
        form: &str,
        scope: &str,
    ) -> Result<Vec<FormRow>, Coded> {
        let unknown = || Coded::new("form-source-unknown-form").with("form", form);
        let known = self
            .modules
            .find(module)
            .ok_or_else(|| Coded::new("host-notice-source-unknown").with("contract", module))?;
        let entries = declared::entries_in(known.catalog().as_ref()).map_err(|why| {
            Coded::new("host-notice-data-contract")
                .with("contract", module)
                .with("cause", why)
        })?;
        let wire = Wire {
            source: 0,
            form: serving(&entries, form).ok_or_else(unknown)?,
            data_type: String::new(),
            scope: scope.to_owned(),
            follows: false,
        };
        part.read(
            job(module.to_owned(), wire, self.limits),
            "page",
            self.limits.time,
        )
    }
}

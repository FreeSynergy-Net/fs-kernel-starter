//! One page with EVERY value the module sends, by its path: the columns of a kind that exists only at run time are in no
//! form map (`Writer::wire_page`). The borders of every other read hold.
//!
//! Pattern: Adapter - the port `fs_forms_run::Writer::wire_page` on `FormSource.page`.

use fs_forms_run::{Coded, WireRow};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::Job;

use super::answer::Limits;
use super::declared;
use super::part::Part;
use super::range::Version;
use super::refusal::refusal_or;
use super::service::{ANSWER, UNREACHABLE, cause, text};
use super::starter::StarterSources;

fn job(
    module: String,
    form: String,
    scope: String,
    limits: Limits,
) -> Job<Result<Vec<WireRow>, Coded>> {
    Box::new(move |client| {
        Box::pin(async move {
            let client: form_source::Client = capnp::capability::FromClientHook::new(client.hook);
            Ok(read(&client, &module, (&form, &scope), &limits).await)
        })
    })
}

async fn read(
    client: &form_source::Client,
    module: &str,
    (form, scope): (&str, &str),
    limits: &Limits,
) -> Result<Vec<WireRow>, Coded> {
    let mut request = client.page_request();
    {
        let mut p = request.get();
        p.set_form(form);
        p.set_scope(scope);
        p.set_limit(limits.rows);
    }
    let answer = request
        .send()
        .promise
        .await
        .map_err(|e| refusal_or(&e, module, "page", UNREACHABLE))?;
    let bad = || cause(ANSWER, module, "page");
    let list = answer
        .get()
        .and_then(form_source::page_results::Reader::get_page)
        .and_then(fs_kernel_interfaces::formsource_capnp::record_page::Reader::get_records)
        .map_err(|_| bad())?;
    if list.len() > limits.rows {
        return Err(cause(ANSWER, module, "limit"));
    }
    let mut out = Vec::new();
    for record in list {
        let mut row = WireRow {
            id: text(record.get_id(), 256).map_err(|()| bad())?,
            values: Vec::new(),
        };
        for v in record
            .get_values()
            .map_err(|_| bad())?
            .iter()
            .take(limits.values)
        {
            row.values.push((
                text(v.get_path(), 256).map_err(|()| bad())?,
                text(v.get_text(), limits.text).map_err(|()| bad())?,
            ));
        }
        out.push(row);
    }
    Ok(out)
}

impl StarterSources {
    /// The records of `form` (`name@x.y.z`, a form the module declares) in `scope`, with all their values.
    ///
    /// # Errors
    /// `form-source-unknown-form`, the refusal of the service, else the codes of the connection.
    pub(super) fn read_wire(
        &self,
        part: &Part,
        module: &str,
        form: &str,
        scope: &str,
    ) -> Result<Vec<WireRow>, Coded> {
        let unknown = || Coded::new("form-source-unknown-form").with("form", form);
        let known = self.modules.find(module).ok_or_else(unknown)?;
        let entries = declared::entries_in(known.catalog().as_ref()).map_err(|_| unknown())?;
        let declared = entries.iter().any(|e| {
            let f = &e.form.form;
            form == fs_kernel_interfaces::forms::key(
                &f.name,
                &Version::new(u64::from(f.major), u64::from(f.minor), 0),
            )
        });
        if !declared {
            return Err(unknown());
        }
        part.read(
            job(
                module.to_owned(),
                form.to_owned(),
                scope.to_owned(),
                self.limits,
            ),
            "page",
            self.limits.time,
        )
    }
}

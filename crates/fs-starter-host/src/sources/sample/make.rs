//! The make of the sample records of a window: the description in, the held units and the records out ([`connect`]).
//!
//! Pattern: Facade over the units (one sample module per `[[source]]`), see the parent module. The reads of the window are ONE `Wires` shared with the
//! real road (`follow.rs`: idle at start, `rescope` after a choice), so the sample road cannot drift from it.

use std::sync::Arc;
use std::time::Instant;

use fs_forms_run::{CatalogBlockForms, Coded, Described, FormRecords, Want, name_of};
use fs_forms_testdata::{SAMPLE_PROVIDER, SampleSpec};
use fs_kernel_types::coded::{ErrorCode, Param, message_key};
use fs_kernel_types::{Clock, FixedClock};

use super::unit::{Unit, wires_of};
use super::writer::SampleWriter;
use crate::sources::connect::identity;
use crate::sources::describe::describe;
use crate::sources::follow::{Wires, idle_at_start};
use crate::sources::held::HeldRecords;
use crate::sources::links::{Held, Links};
use crate::sources::starter::{StarterSources, read_lines};

/// The name the lines and codes of a sample source say (it is no module of the registry).
pub(super) const NAME: &str = "sample";

/// A failure of the test data as a code of the host: `host-notice-sample-<what>` with the code of the builder and its parameters.
pub(super) fn failed<C: ErrorCode>(what: &str, e: &fs_kernel_types::coded::Coded<C>) -> Coded {
    let mut c =
        Coded::new(format!("host-notice-sample-{what}")).with("cause", message_key(e.code()));
    for (k, v) in e.params() {
        c = match v {
            Param::Text(t) => c.with(k, t.clone()),
            Param::Number(n) => c.with(k, n.to_string()),
            other => c.with(k, format!("{other:?}")),
        };
    }
    c
}

/// The records of a window with `--sample-data`: one held sample module per `[[source]]`.
///
/// # Errors
/// `host-notice-sample-no-description` (the window has no description to make test data from), `host-notice-sample-spec` (the
/// wishes cannot be met: the code of the builder is the `cause`), `host-notice-sample-build`, `host-notice-sample-start`.
pub(in crate::sources) fn connect(
    sources: &StarterSources,
    described: Described<'_>,
    wants: &[Want],
) -> Result<Arc<HeldRecords>, Coded> {
    let layout = described
        .layout()
        .ok_or_else(|| Coded::new("host-notice-sample-no-description"))?;
    let specs = SampleSpec::from_description(layout, &CatalogBlockForms, described.sample())
        .map_err(|e| failed("spec", &e))?;
    let began = Instant::now();
    let me = identity(sources.program.as_deref(), sources.slot);
    let mut now = None;
    let mut built = Vec::new();
    let mut all = Vec::new();
    for spec in &specs {
        let mut set = spec.build().map_err(|e| failed("build", &e))?;
        // the "now" of the set (the first source that has one) is the clock of the records, as a real module brings the system clock
        if now.is_none() {
            now = set
                .now_utc(&spec.spec.anchor.zone)
                .map_err(|e| failed("build", &e))?;
        }
        super::bind::commands(&mut set);
        let own = wires_of(&set.declared, spec.source, wants);
        all.extend(own.iter().cloned());
        built.push((set, spec.source, own));
    }
    // ONE list of reads for the window, as on the real road (`connect_with`): a source that reads nothing yet (a template with nothing
    // chosen) is idle, a source that follows a choice is marked, and the records read again after a choice (`Followed::rescope`)
    let wires = Wires::new(all, idle_at_start(wants)).following(wants);
    let mut units: Vec<Arc<Unit>> = Vec::new();
    for (set, source, own) in built {
        units.push(Arc::new(Unit::start(
            set,
            source,
            &own,
            wires.clone(),
            &me,
            sources.limits,
        )?));
    }
    let first = units
        .first()
        .ok_or_else(|| Coded::new("host-notice-sample-no-source"))?;
    let session = Arc::clone(first.session());
    let (forms, problems) = super::writer::read_all(&units)?;
    let mut records = FormRecords {
        provider: SAMPLE_PROVIDER.to_owned(),
        forms,
        problems,
        writer: Some(Arc::new(SampleWriter::new(units))),
        clock: now.map(|m| {
            Arc::new(FixedClock::at(fs_kernel_types::Utc::from_millis(
                m.timestamp_millis(),
            ))) as Arc<dyn Clock>
        }),
        ..FormRecords::default()
    };
    // the words of the module the window reads (the first source, as `connect_wanted` takes it): the same step as a real read, so a head is
    // `person.emails` as the module words it and not the name of the field; a module that is not installed leaves the field names (honest)
    if let Some(known) = wants
        .first()
        .and_then(|w| sources.modules().find(name_of(&w.range)))
    {
        let catalog = known.catalog();
        describe(
            catalog.as_ref(),
            &known.name,
            &mut records,
            &sources.date_data(),
        )?;
    }
    // what was made, never silent (as for a real module): the person can tell sample lines from real ones
    for line in read_lines(NAME, &records, began.elapsed()) {
        eprintln!("{line}");
    }
    // the sample module is no part of the link plan: it is made here, in this process, and only fills the table
    let mut links = Links::default();
    links.put(NAME, Held::Session(session));
    Ok(Arc::new(
        HeldRecords::new(records, NAME, links).following(wants.to_vec(), wires),
    ))
}

//! Rules 8 to 10 of the suite `profile-records`: through a [`ProfileStore`] over the keeper under test, a shipped profile
//! (`sealed` of the subject `run`) is never written, always wins and is never brought back from the records.
//!
//! Pattern: Command (one object per rule) over the store made by [`super::records_world`].

// `Refusal` is the one refusal type of the contract
#![allow(clippy::result_large_err)]

use std::sync::Arc;

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Node;

use super::check::Checked;
use super::codes::SuiteCode;
use super::records_check::{fail, is, records_rule, refused_with, went};
use super::records_world::{RUN, profile, sealed, store};
use crate::profiles::{ProfileRecords, ReportCause};

/// Everything the keeper holds around the names the rules touch.
type Held = (Vec<Node>, Vec<(Option<Node>, Option<String>)>);

fn held(r: &Arc<dyn ProfileRecords>) -> Result<Held, Refusal> {
    let names = ["sealed", "SEALED", "mine", "other", "fine"];
    let each = names
        .iter()
        .map(|n| Ok((r.earlier(RUN, n)?, r.lock_of(RUN, n)?)));
    Ok((r.list(RUN)?, each.collect::<Result<_, Refusal>>()?))
}

fn unchanged(r: &Arc<dyn ProfileRecords>, before: &Held, step: u64) -> Checked {
    is(held(r), before, SuiteCode::WrongValue, step)
}

records_rule!(
    /// Create, update, delete, `value.set`, rename and lock under a shipped name, in either case, are refused; the keeper
    /// holds the same before and after.
    ShippedNotWritten,
    "records-shipped-not-written",
    |r, who| {
        let (s, me) = (store(r.clone()), who);
        went(s.create(me, RUN, profile("mine")).await, 1)?;
        went(s.update(me, RUN, profile("mine")).await, 2)?;
        let before = went(held(&r), 3)?;
        for name in ["sealed", "SEALED"] {
            let writes = [
                s.create(me, RUN, profile(name)).await,
                s.update(me, RUN, profile(name)).await,
                s.delete(me, RUN, name).await,
                s.set_value(me, RUN, name, "command", &["task.done"]).await,
                s.rename(me, RUN, "mine", name).await,
            ];
            for (step, result) in (10..).zip(writes) {
                refused_with(result, &[403], step)?;
            }
            // no stored record has the name, so the store may also answer "not found"
            refused_with(s.rename(me, RUN, name, "other").await, &[403, 404], 20)?;
            refused_with(s.lock(me, RUN, name, Some("why")).await, &[403, 404], 21)?;
        }
        unchanged(&r, &before, 30)
    }
);

records_rule!(
    /// A record planted under a shipped name is reported as shadowed and never offered: the shipped one wins.
    ShippedShadows,
    "records-shipped-shadows",
    |r, _who| {
        let s = store(r.clone());
        went(r.put(RUN, profile("sealed")), 1)?;
        let offered = went(s.offered(RUN).await, 2)?;
        let said = offered
            .reports
            .iter()
            .any(|x| x.name == "sealed" && x.cause == ReportCause::Shadowed);
        if offered.shipped != vec![sealed()] || !offered.stored.is_empty() || !said {
            return Err(fail(SuiteCode::WrongValue, 3));
        }
        is(
            s.profile(RUN, "sealed").await,
            &sealed(),
            SuiteCode::WrongValue,
            4,
        )
    }
);

records_rule!(
    /// Revert, restore and import that would bring a record back under a shipped name are refused; nothing changes.
    ShippedNotBroughtBack,
    "records-shipped-not-brought-back",
    |r, who| {
        let (s, me) = (store(r.clone()), who);
        let mut older = profile("sealed");
        older.values.truncate(1);
        went(r.put(RUN, older.clone()), 1)?;
        went(r.put(RUN, profile("sealed")), 2)?;
        // there is something to bring back, or the rule proves nothing
        is(
            r.earlier(RUN, "sealed"),
            &Some(older),
            SuiteCode::WrongValue,
            3,
        )?;
        let before = went(held(&r), 4)?;
        refused_with(s.revert(me, RUN, "sealed").await, &[403], 5)?;
        let pack = vec![profile("fine"), profile("sealed")];
        refused_with(s.import(me, RUN, pack).await, &[403], 6)?;
        unchanged(&r, &before, 7)?;
        went(r.remove(RUN, "sealed"), 8)?;
        let removed = went(held(&r), 9)?;
        refused_with(s.restore(me, RUN, "sealed").await, &[403], 10)?;
        unchanged(&r, &removed, 11)
    }
);

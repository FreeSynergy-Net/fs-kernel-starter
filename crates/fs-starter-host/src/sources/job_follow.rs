//! A command a module answers with a JOB ("started") is not done yet: the host reads the job until it has ended, so that whoever
//! called learns done, failed, cancelled or "nobody knows". Which module answers so, and in which words, is data ([`JobShape`]).
//! Every turn is a fresh read of the module; nothing is kept. No thread-local and no runtime of the caller is used: it may (and should)
//! run off the UI thread.
//!
//! Pattern: Polling Consumer - ask the job until it ends or the time is up; Deviation: the module offers no watch on one job.

use std::time::{Duration, Instant};

use fs_forms_run::Coded;
use fs_kernel_interfaces::module::RecordId;

use super::declared;
use super::entries::Wire;
use super::invoke::Written;
use super::referenced_door::forms_job;
use super::referred_record::ReferredRecord;
use super::starter::StarterSources;

/// The codes of a job that did not end well (the sentences: `texts/`).
pub(super) const FAILED: &str = "host-job-failed";
pub(super) const CANCELLED: &str = "host-job-cancelled";
pub(super) const UNFINISHED: &str = "host-job-unfinished";

/// How one module says its jobs.
struct JobShape {
    module: &'static str,
    /// The answers of a command that mean "a job was opened"; the record of the answer is its name.
    opened: &'static [&'static str],
    data_type: &'static str,
    form: &'static str,
    scope: &'static str,
    running: &'static str,
    done: &'static str,
    cancelled: &'static str,
}

/// The modules that work by jobs (contract of `fs-module-packages` 0.3.0).
const SHAPES: &[JobShape] = &[JobShape {
    module: "packages",
    opened: &["started", "repeated"],
    data_type: "PackageJob",
    form: "rows",
    scope: "job",
    running: "running",
    done: "done",
    cancelled: "cancelled",
}];

/// The times of following a job.
#[derive(Clone, Copy)]
struct Pace {
    time: Duration,
    poll: Duration,
}

/// Ask `look` for the job until it is no longer running. A read that fails is tried again until the time is up.
fn follow(
    shape: &JobShape,
    module: &str,
    pace: Pace,
    mut look: impl FnMut() -> Result<Option<ReferredRecord>, Coded>,
) -> Result<(), Coded> {
    let end = Instant::now() + pace.time;
    loop {
        let mut last = None;
        match look() {
            Ok(Some(job)) => match job.value("state") {
                Some(s) if s == shape.running => {}
                Some(s) if s == shape.done => return Ok(()),
                Some(s) if s == shape.cancelled => {
                    return Err(Coded::new(CANCELLED).with("module", module));
                }
                _ => {
                    let why = job.value("reason").unwrap_or_default();
                    return Err(Coded::new(FAILED)
                        .with("module", module)
                        .with("reason", why.to_owned()));
                }
            },
            Ok(None) => {}
            Err(why) => last = Some(why.code),
        }
        if Instant::now() >= end {
            let coded = Coded::new(UNFINISHED).with("module", module);
            return Err(match last {
                Some(code) => coded.with("cause", code),
                None => coded,
            });
        }
        std::thread::sleep(pace.poll);
    }
}

impl StarterSources {
    /// The answer of a command of `module` once it has ENDED: an answer that opened a job waits for that job.
    ///
    /// # Errors
    /// The refusal of the command; `host-job-failed` (with the module's reason), `host-job-cancelled`, `host-job-unfinished`.
    pub(super) fn ended(
        &self,
        module: &str,
        answered: Result<Written, Coded>,
    ) -> Result<Written, Coded> {
        let written = answered?;
        let Some(shape) = SHAPES
            .iter()
            .find(|s| s.module == module && s.opened.contains(&written.text.as_str()))
        else {
            return Ok(written);
        };
        let unfinished = || Coded::new(UNFINISHED).with("module", module);
        let id = RecordId::parse(&written.record).ok_or_else(unfinished)?;
        let known = self.modules.find(module).ok_or_else(unfinished)?;
        let entries = declared::entries_in(known.catalog().as_ref()).map_err(|_| unfinished())?;
        let entry = entries
            .iter()
            .find(|e| e.data_type == shape.data_type && e.form.form.name == shape.form)
            .ok_or_else(unfinished)?;
        let part = self.part_later(module);
        let pace = Pace {
            time: self.limits.job_time,
            poll: self.limits.job_poll,
        };
        follow(shape, module, pace, || {
            let wire = Wire {
                source: 0,
                form: entry.form.clone(),
                data_type: shape.data_type.to_owned(),
                scope: shape.scope.to_owned(),
                follows: false,
            };
            let forms = part.read(
                forms_job(module.to_owned(), wire, self.limits),
                "page",
                self.limits.time,
            )?;
            Ok(forms.iter().find_map(|data| ReferredRecord::of(data, &id)))
        })?;
        Ok(written)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(state: &str, reason: &str) -> ReferredRecord {
        ReferredRecord::saying(vec![], Some(&[("state", state), ("reason", reason)]))
    }

    #[test]
    fn a_job_is_followed_until_it_ends_and_a_job_that_never_ends_is_unfinished() {
        let pace = |ms| Pace {
            time: Duration::from_millis(ms),
            poll: Duration::from_millis(1),
        };
        let run = |turns: Vec<ReferredRecord>, ms| {
            let mut turns = turns.into_iter();
            let mut last = job("running", "");
            follow(&SHAPES[0], "packages", pace(ms), || {
                last = turns.next().unwrap_or_else(|| last.clone());
                Ok(Some(last.clone()))
            })
        };
        assert!(run(vec![job("running", ""), job("done", "")], 5000).is_ok());
        let failed = run(vec![job("failed", "refused gate")], 5000).unwrap_err();
        assert_eq!(failed.code, FAILED);
        assert!(
            failed
                .params
                .contains(&("reason".into(), "refused gate".into()))
        );
        let stopped = run(vec![job("cancelled", "")], 5000).unwrap_err();
        assert_eq!(stopped.code, CANCELLED);
        assert_eq!(run(vec![], 5).unwrap_err().code, UNFINISHED);
    }
}

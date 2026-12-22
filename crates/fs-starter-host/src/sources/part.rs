//! The handle of ONE part, the one every road of the host goes over: read, invoke, history. A job runs on the held connection
//! (`Hold::call`); before a read or a write the way's [`Upkeep`] has its say (a service of a replaced package is ended, a foreign one
//! refused), and a connection that no longer answers is opened again through the program's link plan, so no road connects by itself.
//!
//! Pattern: Proxy over `fs_rpc::Hold` + Strategy ([`Upkeep`]: what the way that opened the part has to keep in order).

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::time::{Duration, Instant};

use fs_forms_run::Coded;
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::{Hold, Job};

use super::end::EndOnDrop;
use super::opening::{Opening, Wish};
use super::service::{UNREACHABLE, cause};
use super::starter::StarterSources;
use super::ways::open_part;

/// Strategy: what the way that opened a part keeps in order while the part is used. The default keeps nothing (a part that cannot be
/// replaced under the host's feet).
pub(super) trait Upkeep: Send + Sync {
    /// Before every read and write.
    ///
    /// # Errors
    /// The part must not be used (the code says why).
    fn renew(&self) -> Result<(), Coded> {
        Ok(())
    }

    /// Before a read on a connection that stood already (a new one was asked when it was opened).
    ///
    /// # Errors
    /// The part does not say it is well.
    fn beat(&self) -> Result<(), Coded> {
        Ok(())
    }
}

/// The upkeep of nothing (Null Object).
pub(super) struct NoUpkeep;

impl Upkeep for NoUpkeep {}

/// How a part is opened (again): by the plan, with the same wish.
pub(super) struct Again {
    pub sources: StarterSources,
    pub part: String,
    pub wish: Wish,
}

/// A part just opened: the connection, the upkeep of its way and the end of a service this opening started (one-time run).
pub(super) struct Opened {
    pub hold: Arc<Hold>,
    pub upkeep: Arc<dyn Upkeep>,
    pub end: Option<EndOnDrop>,
}

impl Opened {
    /// What the way left in `opening` for `part`, around its connection.
    pub(super) fn of(hold: Arc<Hold>, opening: &Opening, part: &str) -> Self {
        Self {
            hold,
            upkeep: opening.upkeep(part),
            end: opening.end(part),
        }
    }
}

/// The handle. Field order is drop order: the connection goes first, then the guard that ends the service.
pub(super) struct Part {
    module: String,
    hold: RwLock<Option<Arc<Hold>>>,
    upkeep: Mutex<Arc<dyn Upkeep>>,
    again: Option<Again>,
    end: Mutex<Option<EndOnDrop>>,
    closed: AtomicBool,
}

fn locked<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Part {
    fn with(
        module: &str,
        hold: Option<Arc<Hold>>,
        upkeep: Arc<dyn Upkeep>,
        again: Option<Again>,
        end: Option<EndOnDrop>,
    ) -> Self {
        Self {
            module: module.to_owned(),
            hold: RwLock::new(hold),
            upkeep: Mutex::new(upkeep),
            again,
            end: Mutex::new(end),
            closed: AtomicBool::new(false),
        }
    }

    /// An open part that can be opened again.
    pub(super) fn open(opened: Opened, again: Again) -> Self {
        let module = again.part.clone();
        Self::with(
            &module,
            Some(opened.hold),
            opened.upkeep,
            Some(again),
            opened.end,
        )
    }

    /// A part that is opened by its first job (a call without a window).
    pub(super) fn later(again: Again) -> Self {
        let module = again.part.clone();
        Self::with(&module, None, Arc::new(NoUpkeep), Some(again), None)
    }

    /// A connection that is all there is (in this process: nothing to keep in order, nothing to open again).
    pub(super) fn standing(module: &str, hold: Hold) -> Self {
        Self::with(module, Some(Arc::new(hold)), Arc::new(NoUpkeep), None, None)
    }

    /// Let the part go for good, in the order of a drop: the connection, then the service this run started. No job opens it again.
    pub(super) fn close(&self) {
        let mut hold = self.hold.write().unwrap_or_else(PoisonError::into_inner);
        self.closed.store(true, Ordering::SeqCst);
        *hold = None;
        locked(&self.end).take();
    }

    /// A job on the connection as it stands.
    ///
    /// # Errors
    /// As `Hold::call`; `NotConnected` when the part is not open.
    pub(super) fn call<T: Send + 'static>(&self, job: Job<T>, limit: Duration) -> io::Result<T> {
        let hold = self.hold.read().unwrap_or_else(PoisonError::into_inner);
        match hold.as_ref() {
            Some(hold) => hold.call(job, limit),
            None => Err(io::ErrorKind::NotConnected.into()),
        }
    }

    /// A job that reads: upkeep, a standing connection, the heartbeat, then the job, all within `limit`.
    ///
    /// # Errors
    /// The codes of the upkeep and of the opening, what the job says, `host-notice-data-unreachable` (cause `what`, or `time`).
    pub(super) fn read<T: Send + 'static>(
        &self,
        job: Job<Result<T, Coded>>,
        what: &str,
        limit: Duration,
    ) -> Result<T, Coded> {
        let began = Instant::now();
        if !self.stand(limit)? {
            self.upkeep().beat()?;
        }
        self.run(job, what, limit.saturating_sub(began.elapsed()))
    }

    /// A job that writes: upkeep, a standing connection, then the job ONCE (a write is never sent a second time).
    ///
    /// # Errors
    /// As [`Self::read`].
    pub(super) fn write<T: Send + 'static>(
        &self,
        job: Job<Result<T, Coded>>,
        what: &str,
        limit: Duration,
    ) -> Result<T, Coded> {
        let began = Instant::now();
        self.stand(limit)?;
        self.run(job, what, limit.saturating_sub(began.elapsed()))
    }

    /// As [`Self::write`] for a job whose io error the caller reads itself (an `unimplemented` of the service is not "unreachable").
    ///
    /// # Errors
    /// The codes of the upkeep and of the opening; the io error of the job inside.
    pub(super) fn write_once<T: Send + 'static>(
        &self,
        job: Job<T>,
        limit: Duration,
    ) -> Result<io::Result<T>, Coded> {
        let began = Instant::now();
        self.stand(limit)?;
        Ok(self.call(job, limit.saturating_sub(began.elapsed())))
    }

    fn run<T: Send + 'static>(
        &self,
        job: Job<Result<T, Coded>>,
        what: &str,
        limit: Duration,
    ) -> Result<T, Coded> {
        if limit.is_zero() {
            return Err(cause(UNREACHABLE, &self.module, "time"));
        }
        self.call(job, limit).map_err(|e| {
            let why = if e.kind() == io::ErrorKind::TimedOut {
                "time"
            } else {
                what
            };
            cause(UNREACHABLE, &self.module, why)
        })?
    }

    fn upkeep(&self) -> Arc<dyn Upkeep> {
        Arc::clone(&locked(&self.upkeep))
    }

    /// Make the connection one a job can go over; `true` = it was opened just now.
    fn stand(&self, limit: Duration) -> Result<bool, Coded> {
        // first: a replaced service is ended here, so the question below finds the connection gone
        self.upkeep().renew()?;
        if self.call(still_there(), limit).is_ok() {
            return Ok(false);
        }
        self.reopen()?;
        Ok(true)
    }

    fn reopen(&self) -> Result<(), Coded> {
        let Some(again) = &self.again else {
            return Err(cause(UNREACHABLE, &self.module, "hold"));
        };
        let mut hold = self.hold.write().unwrap_or_else(PoisonError::into_inner);
        if self.closed.load(Ordering::SeqCst) {
            return Err(cause(UNREACHABLE, &self.module, "hold"));
        }
        // the old connection goes first: its thread must not start a service beside the new opening
        *hold = None;
        let opening = Arc::new(Opening::default());
        opening.wish(&again.part, again.wish.clone());
        let ways = again.sources.ways_for(&again.part, &opening);
        let got = open_part(&again.sources.link, &again.part, &ways, &opening);
        // a service this opening started is ended with the handle, even when the opening failed
        if let Some(end) = opening.end(&again.part) {
            locked(&self.end).get_or_insert(end);
        }
        *locked(&self.upkeep) = opening.upkeep(&again.part);
        *hold = Some(*got?);
        Ok(())
    }
}

/// Whether the other side of the held connection answers at all (`hello`, which changes nothing).
fn still_there() -> Job<()> {
    Box::new(|client| {
        Box::pin(async move {
            let source: form_source::Client = capnp::capability::FromClientHook::new(client.hook);
            source
                .hello_request()
                .send()
                .promise
                .await
                .map(drop)
                .map_err(io::Error::other)
        })
    })
}

impl std::fmt::Debug for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Part")
            .field("module", &self.module)
            .finish_non_exhaustive()
    }
}

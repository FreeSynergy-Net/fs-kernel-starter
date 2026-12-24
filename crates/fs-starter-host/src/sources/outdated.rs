//! No work with a module service of a replaced package. After an upgrade the old service keeps running (as long as somebody holds it),
//! while the catalog the host reads is the new one. Before a service is used, the program file of the process that listens on the socket
//! of the module is compared with the installed `service` (device and inode, from `/proc`); no version word is needed, so it holds for
//! every service already published. A replaced one is asked to save, ended through `Control.stop` (the road of the update watcher,
//! [`end_service`]) and waited for; then `ensure_single` starts the installed file. No signal is ever sent.
//!
//! Who may be ended is the rule of fs-rpc (`decide_takeover`): the same user, the same process as seen, and a program file that is the
//! installed one or stood at its path. Anything else is never ended; for a packaged module it is not used either.
//!
//! Linux only: elsewhere nothing is looked at.
//!
//! The facts and the judgement are [`crate::holder`], shared with the windows.
//!
//! Pattern: Guard (a check before the service is used) over the judgement of [`crate::holder`].

use std::path::Path;
use std::time::Duration;

use fs_forms_run::Coded;
use futures::future::LocalBoxFuture;

use super::known::Known;
use crate::registered::ServiceCheck;

/// The code of "the service is the old one and could not be ended"; its sentence is in `texts/` ([`super::outdated_words`]).
pub(super) const OUTDATED: &str = "host-notice-service-outdated";

/// Make sure no service of a replaced `installed` file listens on `socket`; one that does is saved and ended within `limit`.
///
/// # Errors
/// [`OUTDATED`] when a service that is not the installed one stays; `host-notice-data-unreachable` (cause `foreign-user`) for a service
/// of another user.
#[cfg(not(target_os = "linux"))]
#[allow(clippy::unused_async)] // the same call as on Linux
pub(super) async fn renew(_: &Known, _: &Path, _: &Path, _: Duration) -> Result<(), Coded> {
    Ok(())
}

/// Whether the program that listens on `socket` may be used at all, asked on every new connection; nothing is ended here.
///
/// # Errors
/// As [`renew`], for a service that [`renew`] would neither use nor end; on Linux also `host-notice-data-unreachable` (cause
/// `no-listener`) when nobody listens on the socket any more.
#[cfg(not(target_os = "linux"))]
#[allow(clippy::unused_async)] // the same call as on Linux
pub(super) async fn admit(_: &Known, _: &Path, _: &Path) -> Result<(), Coded> {
    Ok(())
}

#[cfg(target_os = "linux")]
pub(super) use linux::{admit, renew};

/// The check of a build whose modules are processes of installed files (this module's rules).
#[derive(Clone, Copy, Debug, Default)]
pub struct ReplacedServices;

impl ServiceCheck for ReplacedServices {
    fn renew<'a>(
        &'a self,
        known: &'a Known,
        installed: &'a Path,
        socket: &'a Path,
        limit: Duration,
    ) -> LocalBoxFuture<'a, Result<(), Coded>> {
        Box::pin(renew(known, installed, socket, limit))
    }

    fn admit<'a>(
        &'a self,
        known: &'a Known,
        installed: &'a Path,
        socket: &'a Path,
    ) -> LocalBoxFuture<'a, Result<(), Coded>> {
        Box::pin(admit(known, installed, socket))
    }
}

#[cfg(target_os = "linux")]
pub(super) mod linux {
    use fs_rpc::Peer;

    use super::{Coded, Duration, Known, OUTDATED, Path};
    use crate::holder::{Seen, judge, listener, own, started};
    use crate::sources::service::{UNREACHABLE, cause};
    use crate::update::{end_service, end_unsaved};

    /// What is done with the listening service.
    #[derive(Debug, PartialEq, Eq)]
    pub(super) enum Act {
        Use,
        End,
    }

    /// Not used, not ended: the code of the notice and its cause.
    pub(super) type Refused = (&'static str, &'static str);

    /// The pure mapping after [`judge`]. A bundled module (a build next to the host) may be served by another build; a packaged one
    /// only by its own file.
    ///
    /// # Errors
    /// The service is neither used nor ended.
    pub(super) fn act(seen: &Seen, packaged: bool) -> Result<Act, Refused> {
        match seen {
            Seen::Current => Ok(Act::Use),
            Seen::Replaced => Ok(Act::End),
            Seen::Stranger if !packaged => Ok(Act::Use),
            Seen::Stranger => Err((OUTDATED, "other-program")),
            Seen::ForeignUser => Err((UNREACHABLE, "foreign-user")),
        }
    }

    /// Save, `Control.stop`, and wait until that very process is gone.
    async fn end(module: &str, socket: &Path, peer: &Peer) -> Result<(), String> {
        // no heartbeat (a stale beat file, an old service that never beat on this name): nothing can be saved from it, so the judged-replaced
        // process is ended through `Control.stop` alone; a service that does not answer that either stays (no signal is ever sent)
        let saved = match end_service(socket).await? {
            Some(saved) => saved.token().to_owned(),
            None => {
                end_unsaved(socket).await?;
                "none".to_owned()
            }
        };
        while started(peer.pid) == peer.start {
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        eprintln!("fs-starter: update-module-ended module={module} saved={saved}");
        Ok(())
    }

    /// What the rule says about the process that listens on `socket` now; `None` = nobody does.
    async fn look(
        known: &Known,
        installed: &Path,
        socket: &Path,
    ) -> Result<Option<(Act, Peer)>, Coded> {
        let Some(peer) = listener(socket).await else {
            return Ok(None);
        };
        let module = &known.name;
        let Some(own) = own(installed) else {
            return Err(cause(OUTDATED, module, "installed-unreadable"));
        };
        let act = act(&judge(&peer, &own), known.packaged())
            .map_err(|(code, why)| cause(code, module, why))?;
        Ok(Some((act, peer)))
    }

    pub(in crate::sources) async fn admit(
        known: &Known,
        installed: &Path,
        socket: &Path,
    ) -> Result<(), Coded> {
        // a connection stands already, so "nobody listens" means the listener went away behind it: never admitted
        match look(known, installed, socket).await? {
            Some(_) => Ok(()),
            None => Err(cause(UNREACHABLE, &known.name, "no-listener")),
        }
    }

    pub(in crate::sources) async fn renew(
        known: &Known,
        installed: &Path,
        socket: &Path,
        limit: Duration,
    ) -> Result<(), Coded> {
        let module = &known.name;
        match look(known, installed, socket).await? {
            None | Some((Act::Use, _)) => Ok(()),
            Some((Act::End, peer)) => tokio::time::timeout(limit, end(module, socket, &peer))
                .await
                .unwrap_or_else(|_| Err("end-timeout".to_owned()))
                .map_err(|why| {
                    eprintln!("fs-starter: update-module-kept module={module} why={why}");
                    // the process id goes with the refusal: the sentence for the person names it (no signal is ever sent by the host)
                    cause(OUTDATED, module, "not-ended").with("pid", peer.pid.to_string())
                }),
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
#[path = "outdated_tests.rs"]
mod tests;

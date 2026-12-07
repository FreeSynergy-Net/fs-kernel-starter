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
//! Pattern: Guard (a check before the service is used) + Policy (`decide_takeover` of fs-rpc) + Gateway (the facts of `/proc`).

use std::path::Path;
use std::time::Duration;

use fs_forms_run::Coded;

use super::known::Known;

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

#[cfg(target_os = "linux")]
pub(super) use linux::renew;

#[cfg(target_os = "linux")]
pub(super) mod linux {
    use std::os::unix::fs::MetadataExt;

    use fs_rpc::{Decision, Image, Own, Peer, Why, decide_takeover};

    use super::{Coded, Duration, Known, OUTDATED, Path};
    use crate::sources::service::{UNREACHABLE, cause};
    use crate::update::end_service;

    /// What the listening process is, seen from the installed file.
    #[derive(Debug, PartialEq, Eq)]
    pub(super) enum Seen {
        /// It runs the installed file.
        Current,
        /// It runs a file that stood where the installed one stands now: ours to end.
        Replaced,
        /// Another program file, or one that cannot be read: never ended.
        Stranger,
        /// Another user: never ended, never used.
        ForeignUser,
    }

    /// The pure decision over the facts; `own.exe` is the installed file.
    pub(super) fn judge(peer: &Peer, own: &Own) -> Seen {
        let current = peer.uid == own.uid
            && peer
                .exe
                .as_ref()
                .is_some_and(|e| (e.dev, e.ino) == (own.exe.dev, own.exe.ino));
        if current {
            return Seen::Current;
        }
        match decide_takeover(peer.start, peer, own) {
            Decision::TakeOver => Seen::Replaced,
            Decision::Refuse(Why::ForeignUser) => Seen::ForeignUser,
            Decision::Refuse(_) => Seen::Stranger,
        }
    }

    /// What is done with the listening service.
    #[derive(Debug, PartialEq, Eq)]
    pub(super) enum Act {
        Use,
        End,
        /// Not used, not ended: the code of the notice and its cause.
        Refuse(&'static str, &'static str),
    }

    /// The pure mapping after [`judge`]. A bundled module (a build next to the host) may be served by another build; a packaged one
    /// only by its own file.
    pub(super) fn act(seen: &Seen, packaged: bool) -> Act {
        match seen {
            Seen::Current => Act::Use,
            Seen::Replaced => Act::End,
            Seen::Stranger if !packaged => Act::Use,
            Seen::Stranger => Act::Refuse(OUTDATED, "other-program"),
            Seen::ForeignUser => Act::Refuse(UNREACHABLE, "foreign-user"),
        }
    }

    /// When the process `pid` started (ticks since boot); `None` = no such process, or only its remains.
    fn started(pid: i32) -> Option<u64> {
        let text = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        // the name stands in brackets and may hold spaces: the fields count from the last `)`
        let mut fields = text.get(text.rfind(')')? + 1..)?.split_whitespace();
        let state = fields.next()?;
        let start = fields.nth(18)?.parse().ok()?;
        (state != "Z" && state != "X").then_some(start)
    }

    fn image(link: &Path, real: &Path) -> Option<Image> {
        let meta = std::fs::metadata(link).ok()?;
        let path = real.to_string_lossy();
        // ` (deleted)` is the word of the kernel for a file without any name left, only then it is cut
        let path = match path.strip_suffix(" (deleted)") {
            Some(cut) if meta.nlink() == 0 => cut.to_owned(),
            _ => path.into_owned(),
        };
        Some(Image {
            dev: meta.dev(),
            ino: meta.ino(),
            path,
        })
    }

    /// The facts about the process that listens on `socket`; `None` = nobody does (or it just ended). The user is the one the socket
    /// says, and only if `/proc/<pid>` says the same.
    async fn listener(socket: &Path) -> Option<Peer> {
        let stream = tokio::net::UnixStream::connect(socket).await.ok()?;
        let cred = stream.peer_cred().ok()?;
        let pid = cred.pid()?;
        let start = Some(started(pid)?);
        let dir = format!("/proc/{pid}");
        let owner = std::fs::metadata(&dir).ok()?.uid();
        let link = Path::new(&dir).join("exe");
        Some(Peer {
            pid,
            uid: if owner == cred.uid() { owner } else { u32::MAX },
            start,
            exe: std::fs::read_link(&link)
                .ok()
                .and_then(|real| image(&link, &real)),
        })
    }

    /// This process and the installed file; the user is the owner of `/proc/self`.
    fn own(installed: &Path) -> Option<Own> {
        Some(Own {
            pid: i32::try_from(std::process::id()).ok()?,
            uid: std::fs::metadata("/proc/self").ok()?.uid(),
            exe: image(installed, &std::fs::canonicalize(installed).ok()?)?,
        })
    }

    /// Save, `Control.stop`, and wait until that very process is gone.
    async fn end(module: &str, socket: &Path, peer: &Peer) -> Result<(), String> {
        let saved = end_service(socket)
            .await?
            .ok_or_else(|| "no-heartbeat".to_owned())?;
        while started(peer.pid) == peer.start {
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        eprintln!(
            "fs-starter: update-module-ended module={module} saved={}",
            saved.token()
        );
        Ok(())
    }

    pub(in crate::sources) async fn renew(
        known: &Known,
        installed: &Path,
        socket: &Path,
        limit: Duration,
    ) -> Result<(), Coded> {
        let Some(peer) = listener(socket).await else {
            return Ok(());
        };
        let module = &known.name;
        let outdated = |why: &str| cause(OUTDATED, module, why);
        let Some(own) = own(installed) else {
            return Err(outdated("installed-unreadable"));
        };
        match act(&judge(&peer, &own), known.packaged) {
            Act::Use => Ok(()),
            Act::End => tokio::time::timeout(limit, end(module, socket, &peer))
                .await
                .unwrap_or_else(|_| Err("end-timeout".to_owned()))
                .map_err(|why| {
                    eprintln!("fs-starter: update-module-kept module={module} why={why}");
                    outdated("not-ended")
                }),
            Act::Refuse(code, why) => Err(cause(code, module, why)),
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
#[path = "outdated_tests.rs"]
mod tests;

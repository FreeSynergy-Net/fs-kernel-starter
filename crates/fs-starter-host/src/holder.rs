//! Who listens on a socket of ours, seen from an installed program file: the facts of `/proc` and the judgement over them. Used before a
//! module service is used ([`crate::sources`], `outdated.rs`) and before a start is handed to a running window (`slots.rs`).
//!
//! Who counts as replaced is the rule of fs-rpc (`decide_takeover`): the same user, the same process as seen, and a program file that
//! stood at the path of the installed one. Linux only.
//!
//! Pattern: Gateway (the facts of `/proc`) + Policy (`decide_takeover` of fs-rpc).

use std::os::unix::fs::MetadataExt;
use std::path::Path;

use fs_rpc::{Decision, Image, Own, Peer, Why, decide_takeover};

/// What the listening process is, seen from the installed file.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Seen {
    /// It runs the installed file.
    Current,
    /// It runs a file that stood where the installed one stands now.
    Replaced,
    /// Another program file, or one that cannot be read.
    Stranger,
    /// Another user.
    ForeignUser,
}

/// The pure decision over the facts; `own.exe` is the installed file.
pub(crate) fn judge(peer: &Peer, own: &Own) -> Seen {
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

/// When the process `pid` started (ticks since boot); `None` = no such process, or only its remains.
pub(crate) fn started(pid: i32) -> Option<u64> {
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
pub(crate) async fn listener(socket: &Path) -> Option<Peer> {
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
pub(crate) fn own(installed: &Path) -> Option<Own> {
    Some(Own {
        pid: i32::try_from(std::process::id()).ok()?,
        uid: std::fs::metadata("/proc/self").ok()?.uid(),
        exe: image(installed, &std::fs::canonicalize(installed).ok()?)?,
    })
}

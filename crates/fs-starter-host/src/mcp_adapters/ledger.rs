//! The `Ledger` port over a file in the state folder of the starter: append-only, created private (0600 on Unix), one line per row:
//! actor, voucher, command, verdict, the argument NAMES and the count of undeclared names. No value is ever written (the row type cannot hold one).
//! A row that cannot be written is a [`LedgerFault`]: the bridge then refuses the call. It moves to fs-module-log when that exists (card).
//!
//! Pattern: Adapter (the port `Ledger`) over an append-only Journal file.

use std::fs::{self, File, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use fs_connection_mcp::{Ledger, LedgerFault, LedgerRow, RefusalCode, Verdict};

/// The name of the ledger file inside the state folder.
pub const LEDGER_FILE: &str = "mcp-ledger.log";

/// The ledger file of the starter.
#[derive(Debug)]
pub struct FileLedger {
    path: PathBuf,
    open: Mutex<Option<File>>,
}

impl FileLedger {
    /// The ledger at `path` (made, private, on the first row). The folder must exist or be makeable by the person.
    #[must_use]
    pub fn at(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
            open: Mutex::new(None),
        }
    }

    /// The ledger in the state folder of the person; `None` where there is none (then the bridge has no ledger and refuses every call).
    #[must_use]
    pub fn standard() -> Option<Self> {
        let place = crate::state_place::StatePlace::standard()?;
        Some(Self::at(&place.folder().join(LEDGER_FILE)))
    }

    fn opened(&self) -> std::io::Result<File> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut options = OpenOptions::new();
        options.create(true).append(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        options.open(&self.path)
    }
}

fn verdict_word(v: &Verdict) -> String {
    match v {
        Verdict::Admitted => "admitted".to_owned(),
        Verdict::Refused(code) => format!("refused:{code}"),
        Verdict::Done => "done".to_owned(),
        Verdict::DoorRefused(code) => format!("door-refused:{code}"),
    }
}

/// The line of a row (no newline). Every part is a checked name or a fixed word: nothing in it can start a new line.
fn line_of(row: &LedgerRow) -> String {
    let names: Vec<&str> = row
        .argument_names()
        .iter()
        .map(fs_connection_mcp::ParamName::as_str)
        .collect();
    format!(
        "actor={}\tvoucher={}\tcommand={}\tverdict={}\targuments={}\tundeclared={}",
        row.actor().as_str(),
        row.voucher().as_str().replace(['\t', '\n', '\r'], " "),
        row.command().as_str(),
        verdict_word(row.verdict()),
        names.join(","),
        row.unknown_arguments()
    )
}

impl Ledger for FileLedger {
    fn append(&self, row: &LedgerRow) -> Result<(), LedgerFault> {
        let fault = || LedgerFault::new(RefusalCode::LEDGER_FAILED);
        let mut held = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        if held.is_none() {
            *held = Some(self.opened().map_err(|_| fault())?);
        }
        let file = held.as_mut().ok_or_else(fault)?;
        // one write call of the whole line: rows of two processes do not mix (O_APPEND)
        file.write_all(format!("{}\n", line_of(row)).as_bytes())
            .and_then(|()| file.flush())
            .map_err(|_| fault())
    }
}

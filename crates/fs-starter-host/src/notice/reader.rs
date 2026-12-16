//! Does a person read what goes to stderr? A start from a desktop entry, the Start menu or a double click has no terminal.
//!
//! Pattern: Strategy per platform behind one function; the rules themselves are pure functions.

/// Unix: any of the three standard streams is a terminal.
#[cfg(any(unix, test))]
fn unix_reads(input: bool, output: bool, error: bool) -> bool {
    input || output || error
}

/// Windows: stderr goes to a file or a pipe (somebody keeps it), or the console is shared with another process (a shell). A console
/// program started by a double click or from the Start menu gets a console of its own, which closes with it: one process.
#[cfg(any(windows, test))]
fn windows_reads(kept: bool, processes_on_console: u32) -> bool {
    kept || processes_on_console > 1
}

#[cfg(unix)]
pub(super) fn someone_reads_stderr() -> bool {
    use std::io::IsTerminal;
    unix_reads(
        std::io::stdin().is_terminal(),
        std::io::stdout().is_terminal(),
        std::io::stderr().is_terminal(),
    )
}

#[cfg(windows)]
pub(super) fn someone_reads_stderr() -> bool {
    use windows_sys::Win32::Storage::FileSystem::{FILE_TYPE_DISK, FILE_TYPE_PIPE, GetFileType};
    use windows_sys::Win32::System::Console::{
        GetConsoleProcessList, GetStdHandle, STD_ERROR_HANDLE,
    };
    let mut ids = [0_u32; 2];
    // SAFETY: the standard handle is only asked for its type (a missing or invalid one gives "unknown"); `ids` holds the two entries
    // the length says, and the call only fills them.
    let (kind, processes) = unsafe {
        (
            GetFileType(GetStdHandle(STD_ERROR_HANDLE)),
            GetConsoleProcessList(ids.as_mut_ptr(), 2),
        )
    };
    windows_reads(matches!(kind, FILE_TYPE_DISK | FILE_TYPE_PIPE), processes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_desktop_start_is_read_by_nobody() {
        assert!(!unix_reads(false, false, false));
        assert!(
            unix_reads(true, false, false),
            "stderr redirected from a shell"
        );
        assert!(unix_reads(false, false, true));
        assert!(
            !windows_reads(false, 1),
            "double click: a console of its own"
        );
        assert!(!windows_reads(false, 0), "no console at all");
        assert!(windows_reads(false, 2), "a shell shares the console");
        assert!(windows_reads(true, 1), "a file or pipe keeps the words");
    }
}

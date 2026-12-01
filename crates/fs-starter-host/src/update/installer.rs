//! The package transaction of Windows: is the Windows Installer at work?
//!
//! Pattern: Strategy – a second `Transaction` for the system that has no dnf, rpm or dpkg. Deviation: the question is a named mutex, not a lock file.
//!
//! Windows Installer (msiexec) sets the mutex `_MSIExecute` only while it processes an execute sequence (Microsoft: "`_MSIExecute` mutex").
//! That page names neither the `Global\` prefix nor an open-by-name check (it recommends `QueryServiceStatusEx` or the return code 1618);
//! the name `Global\_MSIExecute` and the existence check are common practice, NOT taken from that page and NOT measured here against a real
//! msiexec run. Existence is the cautious reading: it can only say "busy" too often (the window restarts later), never "free" during a run.
//! The host only OPENS the mutex (never creates or takes it). A mutex that exists but is denied to us counts as existing.
//! Not covered: other installers (winget, a store update) that do not hold this mutex; the check says nothing about them.

use super::quiet::Transaction;

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED, GetLastError};
use windows_sys::Win32::Storage::FileSystem::SYNCHRONIZE;
use windows_sys::Win32::System::Threading::OpenMutexW;

/// The name Windows Installer uses.
const MSI_MUTEX: &str = "Global\\_MSIExecute";

/// Asks for a named mutex.
#[derive(Clone, Debug)]
pub struct Installer {
    name: Vec<u16>,
}

impl Installer {
    /// The mutex of Windows Installer.
    #[must_use]
    pub fn standard() -> Self {
        Self::named(MSI_MUTEX)
    }

    /// Another name (tests).
    #[must_use]
    pub fn named(name: &str) -> Self {
        Self {
            name: name.encode_utf16().chain(std::iter::once(0)).collect(),
        }
    }
}

impl Transaction for Installer {
    fn busy(&self) -> bool {
        // SAFETY: `name` is a NUL ended UTF-16 string that lives through the call; the handle is closed right here.
        unsafe {
            let handle = OpenMutexW(SYNCHRONIZE, 0, self.name.as_ptr());
            if handle.is_null() {
                return GetLastError() == ERROR_ACCESS_DENIED;
            }
            CloseHandle(handle);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::Threading::CreateMutexW;

    #[test]
    fn a_mutex_that_exists_means_busy_and_closing_it_frees_it() {
        let name = format!("Local\\fs-starter-held-test-{}", std::process::id());
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let installer = Installer::named(&name);
        assert!(!installer.busy(), "no mutex of that name yet");
        // SAFETY: a mutex of our own with a private name; no security attributes; closed below.
        let handle = unsafe { CreateMutexW(std::ptr::null(), 0, wide.as_ptr()) };
        assert!(!handle.is_null(), "the test mutex is created");
        assert!(installer.busy(), "the mutex exists");
        // SAFETY: the handle we just made.
        unsafe { CloseHandle(handle) };
        assert!(!installer.busy(), "free again after the holder let go");
    }

    #[test]
    fn the_standard_name_is_the_one_of_windows_installer() {
        assert_eq!(MSI_MUTEX, "Global\\_MSIExecute");
    }
}

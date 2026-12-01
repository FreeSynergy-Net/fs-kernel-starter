//! The package transaction of Windows: is the Windows Installer at work?
//!
//! Pattern: Strategy – a second `Transaction` for the system that has no dnf, rpm or dpkg. Deviation: the question is a named mutex, not a lock file.
//!
//! Windows Installer (msiexec) holds the global mutex `Global\_MSIExecute` while an installation runs; Microsoft documents it as the way
//! to ask ("`_MSIExecute` mutex", Windows Installer reference). The host only OPENS it (never creates or takes it): a mutex that exists
//! means a transaction is in progress. A mutex that exists but is denied to us counts as existing (it is there, so it is at work).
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

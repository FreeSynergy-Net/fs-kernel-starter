//! What the environment tells the fake module about itself: its name, how long it makes nothing listen (a cold start), when it ends by itself.
//!
//! Pattern: Adapter (the environment variables of a test -> named values; the one place that reads them).

use std::time::Duration;

/// The module name: `FAKE_MODULE` (default `groups`); `by-folder` = the name of the folder this copy sits in (several modules served by
/// copies of the fake in one test).
pub fn module_name() -> String {
    let module = std::env::var("FAKE_MODULE").unwrap_or_else(|_| "groups".into());
    if module != "by-folder" {
        return module;
    }
    std::env::current_exe()
        .ok()
        .and_then(|e| {
            e.parent()?
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
        })
        .expect("the folder of the service")
}

/// `FAKE_START_MS`: a cold start; nothing listens for this long (the socket is not there yet), as a module does that makes its database first.
pub fn wait_for_start() {
    if let Some(ms) = millis("FAKE_START_MS") {
        std::thread::sleep(Duration::from_millis(ms));
    }
}

/// `FAKE_IDLE_MS`: the service ends by itself after this long without a connection (what `MODULE_IDLE` is for a module), so a test can show
/// that it lives while held and ends after the hold dropped; without it the service runs until it is stopped.
pub fn idle() -> Option<Duration> {
    millis("FAKE_IDLE_MS").map(Duration::from_millis)
}

fn millis(name: &str) -> Option<u64> {
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

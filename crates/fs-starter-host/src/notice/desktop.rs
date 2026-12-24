//! The desktop notification (freedesktop Notifications over the session bus) through `notify-rust`.
//!
//! Pattern: Adapter over `notify-rust` as a [`Teller`]. The call runs on its own thread and is waited for only as long as the data
//! says: a bus that does not answer never holds the start, and without a bus or a notification service nothing is shown.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use notify_rust::{Hint, Notification, Timeout, Urgency};

use super::rules::Rules;
use super::{Notice, Teller};

/// The notification of the desktop.
pub(super) struct DesktopNotification {
    rules: &'static Rules,
}

impl DesktopNotification {
    pub(super) fn new(rules: &'static Rules) -> Self {
        Self { rules }
    }

    /// The notification of `notice`: it stays until the person closes it.
    fn made(&self, notice: &Notice) -> Notification {
        let mut made = Notification::new();
        made.summary(&notice.title)
            .body(&escaped(&notice.alone))
            .icon(&self.rules.icon)
            .hint(Hint::DesktopEntry(self.rules.desktop_entry.clone()))
            .urgency(Urgency::Critical)
            .timeout(Timeout::Never);
        made
    }
}

impl Teller for DesktopNotification {
    fn tell(&self, notice: &Notice) {
        let made = self.made(notice);
        within(self.rules.wait, move || {
            let _ = made.show();
        });
    }
}

/// `text` made safe for the body of a notification: the body is markup (`<b>`, `<a>`), so `&`, `<` and `>` are written as entities
/// and a word of ours or a name from a driver can never be read as a tag.
fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            other => out.push(other),
        }
    }
    out
}

/// Runs `job` on its own thread and waits for it at most `wait`.
fn within(wait: Duration, job: impl FnOnce() + Send + 'static) {
    let (done, ended) = mpsc::channel();
    let started = thread::Builder::new().spawn(move || {
        job();
        let _ = done.send(());
    });
    if started.is_ok() {
        let _ = ended.recv_timeout(wait);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;
    use crate::notice::rules::rules;

    // No test here shows a notification: the session bus of the person is never touched.
    #[test]
    fn the_notification_carries_the_words_and_the_data_and_stays() {
        let notice = Notice {
            title: "title".into(),
            beside_lines: "beside".into(),
            alone: "alone".into(),
        };
        let made = DesktopNotification::new(rules()).made(&notice);
        assert_eq!(made.summary, "title");
        assert_eq!(made.body, "alone");
        assert_eq!(made.icon, rules().icon);
        assert_eq!(made.timeout, Timeout::Never);
    }

    #[test]
    fn the_body_never_carries_markup_of_its_own() {
        assert_eq!(escaped("a <b>x</b> & y"), "a &lt;b&gt;x&lt;/b&gt; &amp; y");
        assert_eq!(escaped("plain words"), "plain words");
    }

    #[test]
    fn a_job_that_does_not_end_is_not_waited_for() {
        let ran = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&ran);
        within(Duration::from_secs(5), move || {
            flag.store(true, Ordering::SeqCst);
        });
        assert!(ran.load(Ordering::SeqCst), "an ending job is waited for");
        let (release, blocked) = mpsc::channel::<()>();
        within(Duration::from_millis(10), move || {
            let _ = blocked.recv();
        });
        drop(release);
    }
}

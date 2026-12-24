//! The sentence, the one trait that tells it, and the choice of ways.
//!
//! Pattern: Strategy - [`Teller`], one object per way; the platform and who reads stderr choose them in one place.

#[cfg(any(windows, target_os = "macos"))]
use super::dialog;
#[cfg(all(unix, not(target_os = "macos")))]
use super::{desktop, rules};
use super::{reader, terminal};

/// A sentence for the person, worded from the text objects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Notice {
    /// The headline of a box or a notification.
    pub(crate) title: String,
    /// The sentence where the lines it speaks of stand above it (the terminal).
    pub(crate) beside_lines: String,
    /// The sentence where it stands alone (the screen).
    pub(crate) alone: String,
}

/// Pattern: Strategy - one way to tell the person a [`Notice`]. It never fails the start: a way that cannot show says nothing.
pub(crate) trait Teller {
    /// Tells the person `notice`.
    fn tell(&self, notice: &Notice);
}

/// The ways of this run: the terminal always (it is also what a log keeps), and the screen when nobody reads the terminal.
pub(crate) fn tellers() -> Vec<Box<dyn Teller>> {
    tellers_for(reader::someone_reads_stderr(), screen)
}

/// The way for the screen alone, where nobody reads the terminal (the line on stderr is written by the caller before): none otherwise.
pub(crate) fn screen_tellers() -> Vec<Box<dyn Teller>> {
    screen_tellers_for(reader::someone_reads_stderr(), screen)
}

fn screen_tellers_for(
    read: bool,
    on_screen: impl FnOnce() -> Box<dyn Teller>,
) -> Vec<Box<dyn Teller>> {
    if read { Vec::new() } else { vec![on_screen()] }
}

fn tellers_for(read: bool, on_screen: impl FnOnce() -> Box<dyn Teller>) -> Vec<Box<dyn Teller>> {
    let mut ways: Vec<Box<dyn Teller>> = vec![Box::new(terminal::Terminal)];
    if !read {
        ways.push(on_screen());
    }
    ways
}

#[cfg(any(windows, target_os = "macos"))]
fn screen() -> Box<dyn Teller> {
    Box::new(dialog::MessageBox)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn screen() -> Box<dyn Teller> {
    Box::new(desktop::DesktopNotification::new(rules::rules()))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    struct Silent;

    impl Teller for Silent {
        fn tell(&self, _: &Notice) {}
    }

    #[test]
    fn the_screen_is_used_only_when_nobody_reads_the_terminal() {
        let made = Cell::new(0);
        let screen = || -> Box<dyn Teller> {
            made.set(made.get() + 1);
            Box::new(Silent)
        };
        assert_eq!(tellers_for(true, screen).len(), 1, "terminal only");
        assert_eq!(made.get(), 0);
        assert_eq!(tellers_for(false, screen).len(), 2, "terminal and screen");
        assert_eq!(made.get(), 1);
    }

    #[test]
    fn the_screen_alone_is_used_only_when_nobody_reads_the_terminal() {
        assert!(screen_tellers_for(true, || -> Box<dyn Teller> { Box::new(Silent) }).is_empty());
        assert_eq!(
            screen_tellers_for(false, || -> Box<dyn Teller> { Box::new(Silent) }).len(),
            1
        );
    }
}

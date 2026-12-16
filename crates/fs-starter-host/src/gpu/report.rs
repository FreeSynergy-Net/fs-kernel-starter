//! What the preflight found, kept for the end of the run: the adapter lines and the summary line.
//!
//! Pattern: Value object - made once before the window, printed twice (at the start and again after a graphics failure).

use super::adapter::{Adapter, Summary, Usable};
use super::rules::rules;
use super::survey;

/// The lines of the preflight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Report {
    lines: Vec<String>,
    /// The data of this system names the reason of the summary as a reason to refuse the window.
    refused: bool,
    /// The system and the adapters the lines are about (the sentences tell what the window needs and what was found).
    os: String,
    adapters: Vec<Adapter>,
}

impl Report {
    /// Lists the adapters of the backends this operating system needs (only those are started) and judges them.
    pub(super) fn survey() -> Self {
        Self::survey_of(survey::Scope::Needed)
    }

    /// After a graphics failure: every backend this build knows, so the report shows what else the machine has.
    pub(super) fn survey_all() -> Self {
        Self::survey_of(survey::Scope::All)
    }

    fn survey_of(scope: survey::Scope) -> Self {
        let found = survey::adapters(scope);
        let listed = found.is_some();
        Self::of(
            rules(),
            std::env::consts::OS,
            &found.unwrap_or_default(),
            listed,
        )
    }

    pub(super) fn of(
        rules: &super::rules::Rules,
        os: &str,
        adapters: &[Adapter],
        listed: bool,
    ) -> Self {
        let mut lines: Vec<String> = adapters.iter().map(Adapter::line).collect();
        let summary = Summary::of(rules, os, adapters, listed);
        lines.push(summary.line());
        let refused = summary.usable == Usable::No && rules.refuses(os, &summary.reason);
        Self {
            lines,
            refused,
            os: os.to_owned(),
            adapters: adapters.to_vec(),
        }
    }

    /// A report that says nothing (no survey was asked for).
    pub(super) fn empty() -> Self {
        Self {
            lines: Vec::new(),
            refused: false,
            os: std::env::consts::OS.to_owned(),
            adapters: Vec::new(),
        }
    }

    /// The preflight says no window can work here (`usable=no`) AND the data of this system refuses that reason. An empty report (no
    /// survey) and `unknown` never refuse.
    pub(super) fn refuses_window(&self) -> bool {
        self.refused
    }

    /// The system the report is about (`std::env::consts::OS` values).
    pub(super) fn os(&self) -> &str {
        &self.os
    }

    /// The adapters found, as the sentences show them (`<name> (<backend>, <kind>)`); empty when none or nothing was surveyed.
    pub(super) fn found(&self) -> Vec<String> {
        self.adapters.iter().map(Adapter::found).collect()
    }

    /// Nothing was surveyed.
    pub(super) fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    #[cfg(test)]
    pub(super) fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Every line on stderr, one each.
    pub(super) fn print(&self) {
        for line in &self.lines {
            eprintln!("{line}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::adapter::Kind;

    #[test]
    fn the_report_ends_with_the_summary_after_one_line_per_adapter() {
        let a = Adapter {
            name: "Microsoft Basic Render Driver".into(),
            backend: "dx12".into(),
            kind: Kind::Software,
            driver: "1.0".into(),
            meets_limits: true,
        };
        let r = Report::of(rules(), "windows", std::slice::from_ref(&a), true);
        assert_eq!(r.lines().len(), 2);
        assert!(r.lines()[0].starts_with("gpu: adapter="));
        assert_eq!(r.lines()[1], "gpu-summary: usable=no reason=software-only");
        assert!(r.refuses_window(), "windows: software-only refuses");
        let soft = Adapter {
            backend: "vulkan".into(),
            ..a
        };
        let linux = Report::of(rules(), "linux", &[soft], true);
        assert_eq!(
            linux.lines()[1],
            "gpu-summary: usable=no reason=software-only"
        );
        assert!(!linux.refuses_window(), "linux: warning only");
        assert!(!Report::empty().refuses_window());
        assert!(
            !Report::of(rules(), "plan9", &[], true).refuses_window(),
            "unknown still opens the window"
        );
    }

    #[test]
    fn an_empty_report_prints_nothing() {
        assert_eq!(Report::empty().lines(), [] as [String; 0]);
    }
}

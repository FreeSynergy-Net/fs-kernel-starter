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
    usable: Usable,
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
        Self {
            lines,
            usable: summary.usable,
        }
    }

    /// A report that says nothing (no survey was asked for).
    pub(super) fn empty() -> Self {
        Self {
            lines: Vec::new(),
            usable: Usable::Unknown,
        }
    }

    /// The preflight says no window can work here (`usable=no`). An empty report (no survey) never says so.
    pub(super) fn says_unusable(&self) -> bool {
        self.usable == Usable::No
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
        let r = Report::of(rules(), "windows", &[a], true);
        assert_eq!(r.lines().len(), 2);
        assert!(r.lines()[0].starts_with("gpu: adapter="));
        assert_eq!(r.lines()[1], "gpu-summary: usable=no reason=software-only");
        assert!(r.says_unusable());
        assert!(!Report::empty().says_unusable());
        assert!(
            !Report::of(rules(), "plan9", &[], true).says_unusable(),
            "unknown still opens the window"
        );
    }

    #[test]
    fn an_empty_report_prints_nothing() {
        assert_eq!(Report::empty().lines(), [] as [String; 0]);
    }
}

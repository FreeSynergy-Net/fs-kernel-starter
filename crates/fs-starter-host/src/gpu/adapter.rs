//! One graphics adapter as the person reads it (`gpu: adapter=... backend=... kind=... driver=...`) and the verdict over a list
//! (`gpu-summary: usable=... reason=...`). Both formats are stable: people paste them into reports.
//!
//! Pattern: Value object (parse, don't validate: the words are made once, from the wgpu info) + Specification (the verdict reads the rules).

use super::rules::Rules;

/// What kind of adapter it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Discrete,
    Integrated,
    Virtual,
    Software,
    Other,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Self::Discrete => "discrete",
            Self::Integrated => "integrated",
            Self::Virtual => "virtual",
            Self::Software => "software",
            Self::Other => "other",
        }
    }
}

/// One adapter of the machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Adapter {
    pub name: String,
    /// `dx12`, `vulkan`, `metal`, `gl` (or `webgpu`, `noop`).
    pub backend: String,
    pub kind: Kind,
    pub driver: String,
    /// Whether it meets the limits the window needs (the toolkit's own floor).
    pub meets_limits: bool,
}

/// A text on one line: no line breaks, never empty (`unknown`), so a pasted line stays one line.
fn one_line(text: &str) -> String {
    let flat: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.is_empty() {
        "unknown".to_owned()
    } else {
        flat
    }
}

impl Adapter {
    /// The one line, `gpu: adapter=<name> backend=<..> kind=<..> driver=<..>`.
    pub(super) fn line(&self) -> String {
        format!(
            "gpu: adapter={} backend={} kind={} driver={}",
            one_line(&self.name),
            self.backend,
            self.kind.word(),
            one_line(&self.driver),
        )
    }

    /// What the person is told was found: `<name> (<backend>, <kind>)`.
    pub(super) fn found(&self) -> String {
        format!(
            "{} ({}, {})",
            one_line(&self.name),
            self.backend,
            self.kind.word()
        )
    }

    fn is_hardware(&self) -> bool {
        !matches!(self.kind, Kind::Software)
    }
}

/// Can the window run here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Usable {
    Yes,
    No,
    Unknown,
}

/// The verdict over the adapters of this machine: a warning, never a refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Summary {
    pub usable: Usable,
    pub reason: String,
}

impl Summary {
    /// The one line, `gpu-summary: usable=<yes|no|unknown> reason=<code>`.
    pub(super) fn line(&self) -> String {
        let usable = match self.usable {
            Usable::Yes => "yes",
            Usable::No => "no",
            Usable::Unknown => "unknown",
        };
        format!("gpu-summary: usable={usable} reason={}", self.reason)
    }

    /// The verdict of `adapters` on `os`. `listed` is false when the list could not be made at all (then the answer is `unknown`).
    pub(super) fn of(rules: &Rules, os: &str, adapters: &[Adapter], listed: bool) -> Self {
        let say = |usable, reason: &str| Self {
            usable,
            reason: reason.to_owned(),
        };
        let needed = rules.backends_for(os);
        let Some(first) = needed.first() else {
            return say(Usable::Unknown, "no-rule-for-this-system");
        };
        if !listed {
            return say(Usable::Unknown, "enumeration-failed");
        }
        let fitting: Vec<&Adapter> = adapters
            .iter()
            .filter(|a| needed.contains(&a.backend))
            .collect();
        if fitting.is_empty() {
            return say(Usable::No, &format!("no-{first}"));
        }
        let hardware: Vec<&&Adapter> = fitting.iter().filter(|a| a.is_hardware()).collect();
        if hardware.is_empty() {
            return say(Usable::No, "software-only");
        }
        if hardware.iter().all(|a| !a.meets_limits) {
            return say(Usable::No, "below-limits");
        }
        say(Usable::Yes, "hardware")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::rules::rules;

    fn adapter(name: &str, backend: &str, kind: Kind) -> Adapter {
        Adapter {
            name: name.into(),
            backend: backend.into(),
            kind,
            driver: "10.18.10.4252".into(),
            meets_limits: true,
        }
    }

    #[test]
    fn the_adapter_line_has_the_stable_format() {
        let a = adapter("Intel(R) HD Graphics 4000", "dx12", Kind::Integrated);
        assert_eq!(
            a.line(),
            "gpu: adapter=Intel(R) HD Graphics 4000 backend=dx12 kind=integrated driver=10.18.10.4252"
        );
    }

    #[test]
    fn a_line_never_breaks_and_never_has_an_empty_value() {
        let mut a = adapter("A\nB", "gl", Kind::Other);
        a.driver = String::new();
        assert_eq!(
            a.line(),
            "gpu: adapter=A B backend=gl kind=other driver=unknown"
        );
    }

    #[test]
    fn the_summary_names_the_reasons() {
        let r = rules();
        let warp = adapter("Microsoft Basic Render Driver", "dx12", Kind::Software);
        let vk = adapter("Some GPU", "vulkan", Kind::Discrete);
        let good = adapter("Some GPU", "dx12", Kind::Discrete);
        let s = |os, list: &[Adapter], listed| Summary::of(r, os, list, listed).line();
        assert_eq!(
            s("windows", std::slice::from_ref(&warp), true),
            "gpu-summary: usable=no reason=software-only"
        );
        assert_eq!(
            s("windows", &[], true),
            "gpu-summary: usable=no reason=no-dx12"
        );
        assert_eq!(
            s("windows", std::slice::from_ref(&vk), true),
            "gpu-summary: usable=no reason=no-dx12"
        );
        assert_eq!(
            s("windows", &[warp, good], true),
            "gpu-summary: usable=yes reason=hardware"
        );
        assert_eq!(
            s("linux", &[vk], true),
            "gpu-summary: usable=yes reason=hardware"
        );
        assert_eq!(
            s("windows", &[], false),
            "gpu-summary: usable=unknown reason=enumeration-failed"
        );
        assert_eq!(
            s("plan9", &[], true),
            "gpu-summary: usable=unknown reason=no-rule-for-this-system"
        );
    }

    #[test]
    fn a_card_below_the_limits_is_not_usable() {
        let mut a = adapter("Old", "dx12", Kind::Integrated);
        a.meets_limits = false;
        let s = Summary::of(rules(), "windows", &[a], true);
        assert_eq!(s.line(), "gpu-summary: usable=no reason=below-limits");
    }
}

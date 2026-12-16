//! The conformance kit of [`Icons`] (feature `conformance`): every adapter runs it.
//!
//! Pattern: Template Method — the same questions in the same order for every set; the caller brings the set, a name it holds, a
//! longer form of it that it holds too, and one it does not hold.

use crate::icon_lookup::{IconLookup, IconSize, Icons};
use crate::icon_name::IconName;

/// A rule of [`Icons`] an adapter breaks.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconBreach {
    /// The held name is not found.
    HeldNotFound,
    /// The held name is answered by another name, or the answer forgets what was asked.
    HeldNotExact,
    /// A held longer form is answered by the shorter name, or not found.
    ExactNotPreferred,
    /// The absent name is found.
    AbsentFound,
    /// The missing answer carries another name than the one asked for.
    MissingNamesAnother,
    /// A longer form of the held name is not answered by the held one.
    NoFallback,
    /// A fallback is told as the exact icon, or under the wrong names.
    FallbackNotTold,
    /// A held icon is missing at a very small or very large size.
    SizeLoses,
    /// The same question got two answers.
    AnswerChanged,
}

/// Check `set`, which holds `held` and `narrower` (a longer form of `held`, as `held-rtl`) and has nothing for `absent` (not a
/// longer form of a held name). No breach = conforming.
///
/// # Panics
/// When `narrower` is no longer form of `held`, or `held` is too long to be made longer for the fallback question.
#[must_use]
pub fn check(
    set: &dyn Icons,
    held: IconName,
    narrower: IconName,
    absent: IconName,
) -> Vec<IconBreach> {
    assert_eq!(
        narrower.shorter(),
        Some(held),
        "the narrower name is a longer form of the held one"
    );
    let size = IconSize::pixels(24);
    let mut breaches = Vec::new();
    let first = set.icon(held, size);
    match &first {
        IconLookup::Found(found) if found.is_exact() && found.asked() == held => {}
        IconLookup::Found(_) => breaches.push(IconBreach::HeldNotExact),
        IconLookup::Missing(_) => breaches.push(IconBreach::HeldNotFound),
    }
    if set.icon(held, size) != first {
        breaches.push(IconBreach::AnswerChanged);
    }
    match set.icon(narrower, size) {
        IconLookup::Found(found) if found.answered_as() == narrower => {}
        _ => breaches.push(IconBreach::ExactNotPreferred),
    }
    match set.icon(absent, size) {
        IconLookup::Missing(missing) if missing.name() == absent => {}
        IconLookup::Missing(_) => breaches.push(IconBreach::MissingNamesAnother),
        IconLookup::Found(_) => breaches.push(IconBreach::AbsentFound),
    }
    let longer = IconName::parse(&format!("{}-fskit", held.as_str()))
        .expect("the held name leaves room for the fallback question");
    match set.icon(longer, size) {
        IconLookup::Found(found) if found.asked() == longer && found.answered_as() == held => {}
        IconLookup::Found(_) => breaches.push(IconBreach::FallbackNotTold),
        IconLookup::Missing(_) => breaches.push(IconBreach::NoFallback),
    }
    let loses = [1, 512]
        .into_iter()
        .any(|px| matches!(set.icon(held, IconSize::pixels(px)), IconLookup::Missing(_)));
    if loses {
        breaches.push(IconBreach::SizeLoses);
    }
    breaches
}

//! Reading a family of variants in its order.
//!
//! Pattern: Registry (reading side) – the variants of a family live in one `Registry` of `fs-kernel-registry`, which answers in
//! key order. Order rule, the same for every family: each variant brings a `rank`, this one place sorts by it, the key breaks
//! a tie. A new variant brings its own rank and changes no other.

use fs_kernel_registry::{Keyed, Registry};

/// The variants of `registry`, lowest rank first.
pub(crate) fn ranked<T: ?Sized + Keyed>(
    registry: &'static Registry<T>,
    rank: impl Fn(&T) -> u16,
) -> Vec<&'static T> {
    let mut all: Vec<&'static T> = registry.iter().collect();
    // stable: equal ranks keep the key order of the registry
    all.sort_by_key(|v| rank(v));
    all
}

/// The words of `variants`, as a message lists them.
pub(crate) fn words<T: ?Sized + Keyed>(variants: &[&T]) -> String {
    variants
        .iter()
        .map(|v| v.key())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Equality, hash and `Debug` of a handle `Type(&'static dyn Family)`: equal when the key is equal; `Debug` is the object's
/// name, the name the variant always had.
macro_rules! handle {
    ($handle:ident) => {
        impl PartialEq for $handle {
            fn eq(&self, other: &Self) -> bool {
                self.0.key() == other.0.key()
            }
        }
        impl Eq for $handle {}
        impl std::hash::Hash for $handle {
            fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
                self.0.key().hash(state);
            }
        }
        impl std::fmt::Debug for $handle {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}
pub(crate) use handle;

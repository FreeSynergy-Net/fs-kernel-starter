//! The words of the command slots and channels: triggers, channels, argument names.
//!
//! Pattern: Value Object – the one list of the contract words.

/// The trigger words: the names of the command slots (`kind = "command"`) of the blocks, one list for the contract and the host.
pub mod trigger {
    /// A click without a carry, Enter or Space.
    pub const ACTIVATE: &str = "activate";
    /// The context menu: right click, Shift+F10, menu key.
    pub const MENU: &str = "menu";
    /// An entry put at a place, by pointer or by keys.
    pub const DROP: &str = "drop";
    /// A new entry right here (column foot, empty calendar cell).
    pub const QUICK_ADD: &str = "quick-add";
    /// A new record from a choice list (the offer "New ..." of a `select`, also when it is empty).
    pub const CREATE: &str = "create";
    /// Every trigger word, each once, in kebab case.
    pub const ALL: [&str; 5] = [ACTIVATE, MENU, DROP, QUICK_ADD, CREATE];
}

/// The channel words a base state struct sends on ([`FormWrite::send`](super::FormWrite::send)).
pub mod channel {
    /// A value was changed.
    pub const CHANGE: &str = "change";
}

/// The argument words of the command slots, as the contract's `args` write them, and of the channel [`channel::CHANGE`].
pub mod arg {
    /// The column (group) an entry goes into.
    pub const COLUMN: &str = "column";
    /// The lane (second grouping) an entry goes into.
    pub const LANE: &str = "lane";
    /// The entry it goes before.
    pub const BEFORE: &str = "before";
    /// The changed value as a whole (a changed part goes by the name of the part).
    pub const VALUE: &str = "value";
}

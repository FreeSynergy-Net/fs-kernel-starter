//! The style sheet of the select block.
//!
//! Pattern: none — only theme variables (constants, no behaviour).

/// CSS of the select block: only theme variables. The chosen row is told by the tick and the weight, not by colour alone; a
/// reason of `unsupported` is a tooltip (no extra line). The widest the control grows is `--select-width`, a token of every
/// style (`block_tokens`, 260 px; the same value when no token sheet is installed); a place that gives less (`Select::fit`) makes it narrower. A `width` here would beat the width the code gives
/// (Blinc), so it stands only for a select whose place said nothing (`.fs-select-unfitted`). The rules on `.cn-combobox*` cap Blinc's list of
/// several choices the same way.
pub const STYLES: &str = r"
.fs-select { display: flex; flex-direction: column; gap: var(--space-1); }
.fs-select-trigger { display: flex; flex-direction: row; align-items: center; justify-content: space-between; gap: var(--space-2); padding: var(--space-1) var(--space-2); border-radius: var(--radius-default); border-width: 1px; border-color: var(--border); background: var(--surface); max-width: var(--select-width, 260px); }
.fs-select-trigger:hover { background: var(--accent-subtle); }
.fs-select-value { color: var(--text-primary); font-size: var(--text-sm); }
.fs-select-none { color: var(--text-secondary); font-size: var(--text-sm); }
.fs-select-icon { color: var(--text-secondary); font-size: var(--text-sm); }
.fs-select-empty .fs-select-trigger { border-color: var(--border-focus); }
.fs-select-option { display: flex; flex-direction: row; align-items: center; gap: var(--space-2); padding: var(--space-1) var(--space-2); border-radius: var(--radius-default); border-width: 2px; border-color: transparent; cursor: pointer; }
.fs-select-option:hover { background: var(--accent-subtle); }
.fs-select-label { color: var(--text-primary); font-size: var(--text-sm); }
.fs-select-field { padding: var(--space-1) var(--space-2); border-radius: var(--radius-default); border-width: 1px; border-color: var(--border); background: var(--surface); max-width: var(--select-width, 260px); }
.fs-select .cn-combobox-box, .fs-select .cn-combobox, .fs-select .cn-combobox-content { max-width: var(--select-width, 260px); }
.fs-select .cn-combobox-search { max-width: 100%; }
.fs-select-unfitted .fs-select-trigger, .fs-select-unfitted .fs-select-field, .fs-select-unfitted .cn-combobox-box, .fs-select-unfitted .cn-combobox { width: var(--select-width, 260px); }
";

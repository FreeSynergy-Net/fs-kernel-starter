//! The one call that opens the window of a description, with the first start act of the person when there is one.
//!
//! Pattern: Facade over `fs-forms-run` (the window is its own; the host only picks the entry).

use std::sync::Arc;

/// Runs the window of the description: with the first start act of the person when there is one.
pub(crate) fn open(
    args: &[String],
    sources: &Arc<impl fs_forms_run::Sources + 'static>,
    frontends: &[std::path::PathBuf],
    first: Option<fs_forms_run::FirstAct>,
) -> i32 {
    match first {
        Some(first) => fs_forms_run::run_code_with_first_act(
            args,
            Arc::clone(sources) as Arc<dyn fs_forms_run::Sources>,
            frontends,
            first,
        ),
        None => fs_forms_run::run_code_in(args, &**sources, frontends),
    }
}

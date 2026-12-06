//! The lines a read and a refusal say on stderr (and in `--check-system`): one line per form read, one line per code.
//!
//! Pattern: Formatter (records and codes in, one stable text line out; the words are what the tests and the check read).

use fs_forms_run::{Coded, FormRecords};

/// What a read gave, one line per form: `fs-starter: read module=M form=F records=N ms=T provider=P` (+ ` empty` when the service answered
/// with no record: the service is there, there is just nothing in it).
#[must_use]
pub fn read_lines(module: &str, records: &FormRecords, took: std::time::Duration) -> Vec<String> {
    if records.forms.is_empty() {
        return vec![format!(
            "fs-starter: read module={module} form=- records=0 ms={} provider={:?} no-form",
            took.as_millis(),
            records.provider
        )];
    }
    records
        .forms
        .iter()
        .map(|f| {
            let n = f.rows.len();
            format!(
                "fs-starter: read module={module} form={} records={n} ms={} provider={:?}{}",
                f.declared.form.name,
                took.as_millis(),
                records.provider,
                if n == 0 { " empty" } else { "" }
            )
        })
        .collect()
}

/// The line of a source that gave a problem when the forms were read again (never silent):
/// `fs-starter: reload module=M source=N problem=<code key=value ...>`.
#[must_use]
pub(super) fn reload_problem(module: &str, source: u32, code: &Coded) -> String {
    format!(
        "fs-starter: reload module={module} source={source} problem={}",
        line(code)
    )
}

/// What ONE source of the layout gave: `fs-starter: read form=F source=N scope=S records=R` (the scope as it went on the wire, a filled
/// template included), so an acceptance can tell "the host did not read `lanes:column:<iri>`" from "the module gave nothing". A source
/// that reads nothing is not read and so has no line.
///
/// Pattern: Value Object (one source read, one stable text line; no decision about the kind of source).
#[derive(Clone, Copy, Debug)]
pub struct SourceRead<'a> {
    /// The name of the form read.
    pub form: &'a str,
    /// The number of the source in the layout (counts from 1; `0` = no layout asked).
    pub source: u32,
    /// The scope asked on the wire.
    pub scope: &'a str,
    /// The number of records that came back.
    pub records: usize,
}

impl SourceRead<'_> {
    /// The line as it goes to stderr.
    #[must_use]
    pub fn line(&self) -> String {
        format!(
            "fs-starter: read form={} source={} scope={} records={}",
            self.form, self.source, self.scope, self.records
        )
    }
}

/// A code with its parameters as one line (`code key=value ...`).
#[must_use]
pub fn line(c: &Coded) -> String {
    let params: Vec<String> = c.params.iter().map(|(k, v)| format!("{k}={v}")).collect();
    format!("{} {}", c.code, params.join(" "))
        .trim_end()
        .to_owned()
}

#[cfg(test)]
mod reload_tests {
    use super::*;

    #[test]
    fn a_problem_of_a_reload_is_one_line_with_the_module_the_source_and_the_code() {
        let code = Coded::new("form-source-unknown-scope").with("module", "planning");
        assert_eq!(
            reload_problem("planning", 1, &code),
            "fs-starter: reload module=planning source=1 problem=form-source-unknown-scope module=planning"
        );
    }
}

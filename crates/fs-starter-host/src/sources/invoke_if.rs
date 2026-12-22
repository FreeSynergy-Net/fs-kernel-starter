//! The parameters of the wire call `invokeIf`: command, record, the precondition `expect`, the step and the arguments. One place fills
//! them, so what the host forwards of `Invocation.expect` is tested without a service.
//!
//! Pattern: Builder (the call written once, from one value) - the precondition is the opaque `RevisionToken` text, empty = none.

use fs_forms_run::RevisionToken;
use fs_kernel_interfaces::formsource_capnp::form_source::invoke_if_params;

/// What one `invokeIf` call carries (borrowed from the gesture).
pub(super) struct IfCall<'a> {
    pub(super) key: &'a str,
    pub(super) record: &'a str,
    /// The revision the reader saw; `None` = the command wants no precondition (the wire text is then empty).
    pub(super) expect: Option<&'a RevisionToken>,
    pub(super) run: &'a str,
    pub(super) step: &'a str,
    pub(super) args: &'a [(String, String)],
}

impl IfCall<'_> {
    /// Write the call into the request: the token goes up as it is, never parsed.
    pub(super) fn fill(&self, mut p: invoke_if_params::Builder<'_>) {
        p.set_command(self.key);
        p.set_record(self.record);
        p.set_expect(self.expect.map_or("", RevisionToken::wire));
        let mut s = p.reborrow().init_step();
        s.set_run(self.run);
        s.set_step(self.step);
        let mut list = p.init_args(u32::try_from(self.args.len()).unwrap_or(u32::MAX));
        for (i, (path, value)) in (0..).zip(self.args) {
            let mut v = list.reborrow().get(i);
            v.set_path(path.as_str());
            v.set_text(value.as_str());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(expect: Option<&RevisionToken>) -> String {
        let args = vec![("name".to_owned(), "x".to_owned())];
        let mut msg = capnp::message::Builder::new_default();
        IfCall {
            key: "card.move",
            record: "r1",
            expect,
            run: "run-1",
            step: "s1",
            args: &args,
        }
        .fill(msg.init_root::<invoke_if_params::Builder>());
        let r = msg
            .get_root_as_reader::<invoke_if_params::Reader>()
            .unwrap();
        assert_eq!(r.get_command().unwrap().to_str().unwrap(), "card.move");
        assert_eq!(r.get_args().unwrap().len(), 1);
        r.get_expect().unwrap().to_str().unwrap().to_owned()
    }

    #[test]
    fn no_expectation_goes_up_as_the_empty_text() {
        assert_eq!(written(None), "");
    }

    #[test]
    fn the_token_goes_up_unchanged_as_the_expect_text() {
        let token = RevisionToken::from_wire_text("42").expect("a wire token");
        assert_eq!(written(Some(&token)), "42");
    }
}

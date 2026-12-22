//! Running one command through the module service (`FormSource.invoke`, Level 1), a job on the handle of the part: the contract key, the record and the arguments by the
//! FIELD names of the module go up; a refusal comes back in the ANSWER (`failed` + `problem`) and becomes its kind as a code, a broken
//! line or service (an RPC exception) is `host-notice-data-unreachable`. What the command made or changed (`result`) is given back.
//!
//! Pattern: Command (a value: key, record, arguments) sent over the port; the answer is read as foreign data (clean text, cut).

use fs_forms_run::Coded;
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::Job;

use super::answer::{Limits, clean};
use super::part::Part;
use super::refusal::{kind_code, with_reason};
use super::service::{ANSWER, UNREACHABLE, cause, text};

/// What a command made or changed, as the service says it (`WriteResult`): the record (empty for a delete) and a short text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    /// The id of the record the command made or changed; empty = none (for example a delete).
    pub record: String,
    /// A short text for people (a code, never a foreign sentence); empty = none.
    pub text: String,
}

/// Run `command` (the contract key) on `record` (empty = none) with `args` (field of the module, value as text) over the handle of
/// the part (the check that it is a command of the own name space is made by the caller).
///
/// # Errors
/// The kind of the refusal as a code (`form-source-bad-arguments`, `form-source-forbidden` ...), `host-notice-invoke-failed` for a
/// refusal that has no readable kind, else a code `host-notice-data-*`.
pub(super) fn call(
    part: &Part,
    module: &str,
    command: &str,
    record: &str,
    args: &[(String, String)],
    limits: &Limits,
) -> Result<Written, Coded> {
    let (module, command) = (module.to_owned(), command.to_owned());
    let (record, args, borders) = (record.to_owned(), args.to_vec(), *limits);
    let job: Job<Result<Written, Coded>> = Box::new(move |client| {
        Box::pin(async move {
            let client: form_source::Client = capnp::capability::FromClientHook::new(client.hook);
            Ok(send(&client, &module, &command, &record, &args, &borders).await)
        })
    });
    part.write(job, "invoke", limits.time)
}

async fn send(
    client: &form_source::Client,
    module: &str,
    command: &str,
    record: &str,
    args: &[(String, String)],
    limits: &Limits,
) -> Result<Written, Coded> {
    let mut request = client.invoke_request();
    {
        let mut p = request.get();
        p.set_command(command);
        p.set_record(record);
        let mut list = p.init_args(u32::try_from(args.len()).unwrap_or(u32::MAX));
        for (i, (path, value)) in (0..).zip(args) {
            let mut v = list.reborrow().get(i);
            v.set_path(path.as_str());
            v.set_text(value.as_str());
        }
    }
    let answer = request
        .send()
        .promise
        .await
        .map_err(|_| cause(UNREACHABLE, module, "invoke"))?;
    let answer = answer.get().map_err(|_| cause(ANSWER, module, "invoke"))?;
    read_answer(answer, module, command, limits)
}

/// The answer of `invoke` as the host takes it: a refusal is its kind as a code, a done command is what it wrote.
fn read_answer(
    answer: form_source::invoke_results::Reader<'_>,
    module: &str,
    command: &str,
    limits: &Limits,
) -> Result<Written, Coded> {
    if answer.get_failed() {
        let problem = answer.get_problem().ok();
        let text_of = |t: capnp::Result<capnp::text::Reader<'_>>| {
            t.ok()
                .and_then(|t| t.to_str().ok())
                .unwrap_or("")
                .to_owned()
        };
        let kind = problem
            .and_then(|p| p.get_type().ok())
            .and_then(|t| t.to_str().ok().and_then(kind_code));
        let said = cause(
            kind.as_deref().unwrap_or("host-notice-invoke-failed"),
            module,
            "service",
        )
        .with("command", command);
        return Err(match problem {
            Some(p) => with_reason(
                said,
                &text_of(p.get_title()),
                &text_of(p.get_detail()),
                p.get_status(),
            ),
            None => said,
        });
    }
    written(answer.get_result(), limits).map_err(|()| cause(ANSWER, module, "result"))
}

fn written(
    result: capnp::Result<fs_kernel_interfaces::formsource_capnp::write_result::Reader<'_>>,
    limits: &Limits,
) -> Result<Written, ()> {
    let result = result.map_err(|_| ())?;
    Ok(Written {
        record: text(result.get_record(), 256)?,
        text: clean(
            result
                .get_text()
                .map_err(|_| ())?
                .to_str()
                .map_err(|_| ())?,
            limits.text,
        ),
    })
}

impl super::starter::StarterSources {
    /// The raw contract key of `command` if it is a command of the OWN name space of `module` that is in its set (border 6).
    ///
    /// # Errors
    /// `host-notice-invoke-foreign`.
    pub(super) fn own_key(&self, module: &str, command: &str) -> Result<String, Coded> {
        // only a command of the OWN name space that is in the set goes through; the service gets the raw contract key, never the id
        let key = self
            .modules
            .commands(module)
            .find(|e| e.command.id.as_str() == command)
            .and_then(|e| e.key.as_deref());
        let own = command
            .strip_prefix(module)
            .is_some_and(|r| r.starts_with('.'));
        key.filter(|_| own).map(str::to_owned).ok_or_else(|| {
            Coded::new("host-notice-invoke-foreign")
                .with("module", module)
                .with("command", command)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An answer of `invoke`: `failed`, the type of the problem, the record and the text of the result.
    fn answer(
        failed: bool,
        problem_type: &str,
        record: &str,
        text: &str,
    ) -> capnp::message::Builder<capnp::message::HeapAllocator> {
        let mut msg = capnp::message::Builder::new_default();
        let mut r = msg.init_root::<form_source::invoke_results::Builder>();
        r.set_failed(failed);
        r.reborrow().init_problem().set_type(problem_type);
        let mut w = r.init_result();
        w.set_record(record);
        w.set_text(text);
        msg
    }

    fn read(
        msg: &capnp::message::Builder<capnp::message::HeapAllocator>,
    ) -> Result<Written, Coded> {
        let r = msg
            .get_root_as_reader::<form_source::invoke_results::Reader>()
            .unwrap();
        read_answer(r, "planning", "card.move", &Limits::default())
    }

    #[test]
    fn a_refusal_gives_its_kind_as_the_code_and_a_kind_nobody_can_read_gives_failed() {
        let c = read(&answer(true, "form-source-bad-arguments", "", "")).unwrap_err();
        assert_eq!(c.code, "form-source-bad-arguments");
        assert!(c.params.contains(&("command".into(), "card.move".into())));
        let c = read(&answer(true, "https://x.example/evil", "", "")).unwrap_err();
        assert_eq!(c.code, "host-notice-invoke-failed");
    }

    #[test]
    fn a_refusal_carries_the_reason_of_its_problem_clean_and_cut() {
        let mut msg = answer(true, "form-source-bad-arguments", "", "");
        {
            let r = msg
                .get_root::<form_source::invoke_results::Builder>()
                .unwrap();
            let mut p = r.get_problem().unwrap();
            p.set_detail(format!("missing \u{1b}[31mboard\n{}", "x".repeat(500)));
            p.set_status(400);
        }
        let c = read(&msg).unwrap_err();
        let get = |k: &str| {
            c.params
                .iter()
                .find(|(n, _)| n == k)
                .map(|(_, v)| v.clone())
        };
        let reason = get("reason").expect("reason");
        assert!(
            reason.starts_with("missing \u{FFFD}[31mboard\u{FFFD}xxx"),
            "{reason}"
        );
        assert!(reason.len() <= 120 && !reason.contains('\n'));
        assert_eq!(get("status").as_deref(), Some("400"));
        let names: Vec<&str> = c.params.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(names, ["module", "cause", "command", "reason", "status"]);
    }

    #[test]
    fn a_done_command_gives_the_record_it_made_with_clean_text() {
        let got = read(&answer(false, "", "card-7", "ok\u{1b}[31m")).unwrap();
        assert_eq!(got.record, "card-7");
        assert_eq!(got.text, "ok\u{FFFD}[31m");
        assert_eq!(
            read(&answer(false, "", "", "")).unwrap(),
            Written::default()
        );
    }
}

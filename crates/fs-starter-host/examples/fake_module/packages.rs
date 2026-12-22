//! A made-up package door (module name `packages`): the parts of the contract of `single-record` of fs-module-packages that a person's
//! yes stands on. `package.install` is `expect: required` (the revision of the row stands for the shown set; missing or another one is
//! refused `set-changed`), `package.uninstall` takes none. Every command that arrives is noted in `FAKE_READ_LOG`.
//!
//! Records (the scope of the read is the record): `fs-app` (absent, brings `fs-lib-a`), `fs-moved` (absent, the set changes after the
//! read), `fs-blind` (absent, a list and no revision), `fs-here` (installed).
//!
//! Pattern: Fixture (a fake door with the rules of the real one).

use std::io::Write;

use capnp_rpc::new_client;
use fs_kernel_interfaces::forms::FORM_SOURCE_LEVEL;
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::{Caller, Heartbeat, PerConnection};

/// The service of the package door: the module name `packages` serves it instead of the groups data.
pub struct Door {
    _beat: Heartbeat,
}

impl Door {
    pub fn new(beat: Heartbeat) -> Self {
        Self { _beat: beat }
    }
}

impl PerConnection for Door {
    fn bootstrap(&mut self, _: &Caller) -> capnp::capability::Client {
        let root: form_source::Client = new_client(Packages);
        root.client
    }
}

/// The revision the door expects for `record`.
fn current(record: &str) -> String {
    format!("seen:{record}")
}

/// What the door says of a record: the state, what comes along, the revision it tells and the command it allows.
struct Row {
    state: &'static str,
    with: &'static str,
    revision: Option<String>,
    may: &'static str,
}

fn row(record: &str) -> Row {
    let absent = |revision| Row {
        state: "absent",
        with: "fs-lib-a",
        revision,
        may: "package.install",
    };
    match record {
        "fs-moved" => absent(Some("old".to_owned())),
        "fs-blind" => absent(None),
        "fs-here" => Row {
            state: "installed",
            with: "",
            revision: None,
            may: "package.uninstall",
        },
        _ => absent(Some(current(record))),
    }
}

/// The door's answer to a command: `None` = done, else the detail of the refusal.
fn decide(command: &str, record: &str, expect: &str) -> Option<&'static str> {
    if let Some(path) = std::env::var_os("FAKE_READ_LOG")
        && let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
    {
        let _ = writeln!(file, "invoked {command} {record} {expect}");
    }
    match command {
        "package.install" if expect != current(record) => Some("set-changed"),
        "package.uninstall" if !expect.is_empty() => Some("no expect here"),
        _ => None,
    }
}

/// One connection of the package door.
#[derive(Clone, Copy)]
struct Packages;

#[allow(clippy::unused_async_trait_impl)] // the generated trait wants async methods
impl form_source::Server for Packages {
    async fn hello(
        self: capnp::capability::Rc<Self>,
        _: form_source::HelloParams,
        mut results: form_source::HelloResults,
    ) -> Result<(), capnp::Error> {
        let mut r = results.get();
        r.set_level(FORM_SOURCE_LEVEL);
        r.set_provider("fake");
        Ok(())
    }

    async fn page(
        self: capnp::capability::Rc<Self>,
        params: form_source::PageParams,
        mut results: form_source::PageResults,
    ) -> Result<(), capnp::Error> {
        let record = params.get()?.get_scope()?.to_str()?.to_owned();
        let found = row(&record);
        let mut list = results.get().init_page().init_records(1);
        let mut out = list.reborrow().get(0);
        out.set_id(record.as_str());
        if let Some(revision) = &found.revision {
            out.set_revision(revision.as_str());
        }
        out.reborrow().init_may(1).set(0, found.may);
        let values = [
            ("label", record.as_str()),
            ("state", found.state),
            ("with", found.with),
        ];
        let mut all = out.init_values(3);
        for (i, (path, text)) in (0u32..).zip(values) {
            let mut value = all.reborrow().get(i);
            value.set_path(path);
            value.set_text(text);
        }
        Ok(())
    }

    async fn invoke(
        self: capnp::capability::Rc<Self>,
        params: form_source::InvokeParams,
        mut results: form_source::InvokeResults,
    ) -> Result<(), capnp::Error> {
        let p = params.get()?;
        let command = p.get_command()?.to_str()?;
        let record = p.get_record()?.to_str()?;
        let mut out = results.get();
        match decide(command, record, "") {
            None => out.init_result().set_record(record),
            Some(detail) => {
                out.set_failed(true);
                let mut problem = out.init_problem();
                problem.set_type("form-source-rejected");
                problem.set_detail(detail);
                problem.set_status(409);
            }
        }
        Ok(())
    }

    async fn invoke_if(
        self: capnp::capability::Rc<Self>,
        params: form_source::InvokeIfParams,
        mut results: form_source::InvokeIfResults,
    ) -> Result<(), capnp::Error> {
        let p = params.get()?;
        let command = p.get_command()?.to_str()?;
        let record = p.get_record()?.to_str()?;
        let expect = p.get_expect()?.to_str()?;
        let mut out = results.get();
        match decide(command, record, expect) {
            None => out.init_result().set_record(record),
            Some(detail) => {
                out.set_failed(true);
                let mut problem = out.init_problem();
                problem.set_type("form-source-rejected");
                problem.set_detail(detail);
                problem.set_status(409);
            }
        }
        Ok(())
    }
}

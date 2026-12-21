//! The production [`SeatLink`]: per call it connects to the socket of the module that answers the command, NARROWS the connection to the AI
//! (`narrowToAi(<actor name>)`, a bot of the connection's person, read-only) and reads one page of the form of the command's kind through
//! the narrowed client. The door of the module decides (the read word of the kind in the profile `seat.ai.reader`; `form.read` never clears an
//! AI seat); this link adds no right and never uses the connection's own (person) client for a read: a narrowing that is refused ends the call.
//!
//! Fail closed: no route, no socket, no connection, a refused narrowing or page is a [`LinkFault`] with the door's code.
//! Honest limit: a process of the same operating-system user can skip the narrowing and connect as the person; this is attribution, not a
//! boundary (V1 gate: one OS user per process).
//!
//! Pattern: Adapter (the contract's `FormSource` client behind the port `SeatLink`); each call runs on its own thread with its own runtime
//! (the capability is not `Send`, and the bridge may call from inside a runtime).

use std::path::PathBuf;
use std::sync::Arc;

use capnp::text::Reader as Text;
use fs_connection_mcp::{AiActor, Arguments, CommandKey};
use fs_interfaces::formsource_capnp::form_source;
use serde_json::{Map, Value, json};

use super::door::{LinkAnswer, LinkFault, SeatLink};
use super::routes::Routes;

/// The most records one call asks for (a page; the module may give fewer).
const PAGE: u32 = 100;

/// Where the socket of a module is.
pub type Sockets = Arc<dyn Fn(&str) -> Option<PathBuf> + Send + Sync>;

/// The seat link over the sockets of the modules.
pub struct SocketSeatLink {
    routes: Routes,
    sockets: Sockets,
}

impl SocketSeatLink {
    /// The link of the installed system: the socket is `default_socket(<module>)`.
    #[must_use]
    pub fn standard(routes: Routes) -> Self {
        Self::over(routes, Arc::new(fs_rpc_seat::default_socket))
    }

    /// A link over named sockets (tests).
    #[must_use]
    pub fn over(routes: Routes, sockets: Sockets) -> Self {
        Self { routes, sockets }
    }
}

/// The code of a refusal of the door: the contract's `form-source-<word>` as the bridge carries it; what is not known is `forbidden`.
fn fault_of(e: &capnp::Error) -> LinkFault {
    let Some(p) = fs_rpc_seat::Problem::from_error(e) else {
        return LinkFault("no-seat");
    };
    if p.detail.contains("ai-off") {
        return LinkFault("ai-off");
    }
    LinkFault(match p.problem_type.as_str() {
        "form-source-bad-arguments" => "bad-arguments",
        "form-source-unknown-form" => "unknown-form",
        _ => "forbidden",
    })
}

fn text(t: capnp::Result<Text<'_>>) -> Option<String> {
    Some(t.ok()?.to_str().ok()?.to_owned())
}

async fn read(socket: PathBuf, form: String, name: String) -> Result<LinkAnswer, LinkFault> {
    let no_seat = |_| LinkFault("no-seat");
    let wide = fs_rpc_seat::connect::<form_source::Client>(&socket)
        .await
        .map_err(no_seat)?;
    let mut ask = wide.client.narrow_to_ai_request();
    ask.get().set_name(name.as_str());
    let narrowed = ask
        .send()
        .promise
        .await
        .and_then(|r| r.get()?.get_client())
        .map_err(|e| fault_of(&e))?;
    let mut req = narrowed.page_request();
    req.get().set_form(form.as_str());
    req.get().set_limit(PAGE);
    let reply = req.send().promise.await.map_err(|e| fault_of(&e))?;
    let page = reply
        .get()
        .and_then(form_source::page_results::Reader::get_page)
        .map_err(|_| LinkFault("no-seat"))?;
    let mut records = Vec::new();
    for r in page.get_records().map_err(|_| LinkFault("no-seat"))? {
        let mut row = Map::new();
        row.insert(
            "id".into(),
            Value::String(text(r.get_id()).unwrap_or_default()),
        );
        for v in r.get_values().map_err(|_| LinkFault("no-seat"))? {
            let (Some(path), Some(value)) = (text(v.get_path()), text(v.get_text())) else {
                continue;
            };
            match row.remove(&path) {
                None => row.insert(path, Value::String(value)),
                Some(Value::Array(mut many)) => {
                    many.push(Value::String(value));
                    row.insert(path, Value::Array(many))
                }
                Some(one) => row.insert(path, json!([one, value])),
            };
        }
        records.push(Value::Object(row));
    }
    let mut fields = vec![("records".to_owned(), Value::Array(records))];
    if page.get_has_total() {
        fields.push(("total".to_owned(), json!(page.get_total())));
    }
    Ok(LinkAnswer { fields })
}

impl SeatLink for SocketSeatLink {
    fn call(
        &self,
        actor: &AiActor,
        command: &CommandKey,
        _: &Arguments,
    ) -> Result<LinkAnswer, LinkFault> {
        let route = self.routes.of(command).ok_or(LinkFault("no-seat"))?;
        let socket = (self.sockets)(&route.module).ok_or(LinkFault("no-seat"))?;
        let name = actor.name().as_str().to_owned();
        // its own thread and runtime: the capability is bound to one thread, and a call from inside a runtime may not block on another
        std::thread::scope(|s| {
            s.spawn(|| {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|_| LinkFault("no-seat"))?;
                let local = tokio::task::LocalSet::new();
                local.block_on(&rt, read(socket, route.form, name))
            })
            .join()
            .unwrap_or(Err(LinkFault("no-seat")))
        })
    }
}

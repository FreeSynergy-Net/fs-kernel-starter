//! The first reader of the settings in the host (E3): `fs.open.when-open` ([`WhenOpen`]) from the settings service of the person.
//! The scaffold's own file `catalog/settings.toml` is the catalog (one reader, `CatalogFile` of fs-settings); the values come from
//! the service over the contract `settings` (`ensure_service` + `RpcSettingsStore` of fs-settings-rpc). Whose connection it is, the
//! system says (the peer of the socket); this module sends no name of a person.
//!
//! No service (not installed, does not start, does not answer): the value is the default of the declaration (`ask`) and ONE visible
//! line says so (`yellow`), never a crash and never silence. A lock of the administrator is shown with its reason.
//!
//! The value is only read here. What opens with it (`decide`, the question) follows with O4/O5; until then [`OpenSetting`] is
//! handed next to the start.
//!
//! Pattern: Adapter (`Settings` of fs-settings in, the one value of the host out) + Null object (no service: the default).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use std::ffi::OsStr;

use fs_rpc::{CommandStarter, Expected, SingleTimes};
use fs_settings::{Catalog, CatalogFile, Coded, ProgramName, SettingCode, Settings};
use fs_settings::{NoSystem, SettingKey, Value};
use fs_settings_rpc::{
    ClientTimes, RpcSettingsStore, ensure_service_with, find_service_program, unreachable_at,
};
use fs_starter::{StarterSettings, WHEN_OPEN, WhenOpen, scaffold_catalog};

use crate::look::Wanted;
use crate::look_read::wanted_among;
use crate::look_registry::standard;
use crate::open_setting_waiting::WaitingForOwner;
use crate::registered::SettingsStart;
use fs_components_styles::theme_registry::ThemeRegistry;

/// The name of the socket of the person's settings service (`socket_program(false)` in fs-settings-server, `serve.rs:41`).
pub const SOCKET_PROGRAM: &str = "settings";

/// §9.4 of the draft: asking cannot be remembered yet (`SettingsRemember` follows with C2); once per process, the host says it.
pub const REMEMBER_LINE: &str = "fs-starter: yellow remember-unavailable key=fs.open.when-open (remembering the answer is not there yet; it is asked every time)";

/// What the host knows about `fs.open.when-open` at the start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenSetting {
    /// The effective value (the default `Ask` when the service cannot be reached).
    pub when_open: WhenOpen,
    /// The reason of the administrator's lock, when the value is locked.
    pub locked: Option<String>,
    /// Why the value is only the default (`store-unreachable`, ...), as a code with its parameters.
    pub notice: Option<Coded<SettingCode>>,
}

impl OpenSetting {
    /// The value of the declaration's default, with the reason it is only that.
    #[must_use]
    pub fn unavailable(why: Coded<SettingCode>) -> Self {
        Self {
            when_open: WhenOpen::default(),
            locked: None,
            notice: Some(why),
        }
    }

    /// The lines the person sees (stderr): the state line, and, while the question cannot be remembered, the yellow line that says so.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        let mut all: Vec<String> = self.line().into_iter().collect();
        if self.when_open == WhenOpen::Ask {
            // §9.4: no `Remembers` is wired (`NoRemember`): the question comes without the box, and this line says why
            all.push(REMEMBER_LINE.to_owned());
        }
        all
    }

    /// The state line (stderr), or `None` when there is nothing to say.
    #[must_use]
    pub fn line(&self) -> Option<String> {
        // a service that only waits for its owner is no fault to say: the value stays the default (`ask`), nothing yellow
        if let Some(why) = self.notice.as_ref().filter(|w| !WaitingForOwner::is(w)) {
            return Some(format!(
                "fs-starter: yellow {} key=fs.open.when-open value={}",
                why.clone().erase(),
                self.when_open.as_choice()
            ));
        }
        self.locked.as_ref().map(|reason| {
            format!(
                "fs-starter: ok locked key=fs.open.when-open value={} reason={reason}",
                self.when_open.as_choice()
            )
        })
    }
}

/// The catalog of the scaffold's file (the one `Catalog` the host opens its settings with); the lists of the look from the registry of this machine.
///
/// # Errors
/// `catalog-invalid` (never for the file of this crate; a test proves it).
pub fn catalog() -> Result<Catalog, Coded<SettingCode>> {
    CatalogFile::gather(&[&scaffold_catalog(&standard())?])
}

/// The key `fs.open.when-open`.
fn key() -> Result<SettingKey, Coded<SettingCode>> {
    StarterSettings::key(WHEN_OPEN)
}

/// The value out of opened settings: the layers decide (`resolve`: lock, program, person, default), not this code.
#[must_use]
pub fn read(settings: &Settings) -> OpenSetting {
    let found = key().ok().and_then(|k| settings.get(&k));
    let Some(e) = found else {
        let gone = Coded::new(SettingCode::NotDeclared).with_text("key", "fs.open.when-open");
        return OpenSetting::unavailable(gone);
    };
    let when_open = match &e.value {
        Value::Choice(word) => WhenOpen::from_choice(word).unwrap_or_default(),
        _ => WhenOpen::default(),
    };
    let unreachable = settings
        .problems()
        .into_iter()
        .find(|p| p.code() == SettingCode::StoreUnreachable);
    OpenSetting {
        when_open,
        locked: e.lock.map(|l| l.reason),
        notice: unreachable,
    }
}

/// The place of the system programs the service program is looked for in, after the folder of `running` (never `PATH`). Windows has
/// no such folder: `None`, never an empty path (that would be the current folder).
#[must_use]
pub fn system_bin() -> Option<&'static Path> {
    (!cfg!(windows)).then(|| Path::new("/usr/bin"))
}

/// The program of the settings MODULE, installed like every module (`<modules>/settings/service`): the one server of the socket
/// [`SOCKET_PROGRAM`], the same file a window of the module starts. Asked only for the real system (`usr_bin` is [`system_bin`]), so
/// a test that names its own folder never reads what the machine has installed. Without the module the older program is looked for.
fn module_service(usr_bin: Option<&Path>) -> Option<PathBuf> {
    usr_bin.filter(|d| Some(*d) == system_bin())?;
    crate::sources::Modules::in_places(&fs_starter::SystemPlaces::standard())
        .find(SOCKET_PROGRAM)?
        .service()
        .ok()
}

/// The service program beside `running`, else in `system_bin`. Only absolute folders are asked.
#[must_use]
pub fn service_program(running: &Path, system_bin: Option<&Path>) -> Option<PathBuf> {
    let beside = running.parent().filter(|d| d.is_absolute());
    let system = system_bin.filter(|d| d.is_absolute());
    let first = beside.or(system)?;
    // `find_service_program` asks two folders: without a system folder the first one stands for both
    find_service_program(&first.join("fs-starter"), system.unwrap_or(first))
}

/// Starts (if needed) the service on `socket` and opens the settings of `program` with `catalog` over it. `running` is the file of this
/// program; the service program (`fs-settings serve --socket S`) is looked for beside it, then in `usr_bin` (a test names an empty folder).
///
/// # Errors
/// `store-unreachable` (with its cause) when the service program is not there or does not start or answer.
pub fn open_settings(
    program: &ProgramName,
    catalog: Catalog,
    socket: &Path,
    running: &Path,
    usr_bin: Option<&Path>,
    times: &SingleTimes,
) -> Result<Settings, Coded<SettingCode>> {
    let store = open_store(program, socket, running, usr_bin, times)?;
    Ok(Settings::open(
        program.clone(),
        catalog,
        store,
        Arc::new(NoSystem),
    ))
}

/// The store of [`open_settings`]: the service is started when needed and connected to with `open()`.
pub(crate) fn open_store(
    program: &ProgramName,
    socket: &Path,
    running: &Path,
    usr_bin: Option<&Path>,
    times: &SingleTimes,
) -> Result<Arc<RpcSettingsStore>, Coded<SettingCode>> {
    let Some(exe) = module_service(usr_bin).or_else(|| service_program(running, usr_bin)) else {
        return Err(unreachable_at(socket).with_text("cause", "no-server"));
    };
    let starter = CommandStarter::new(
        &exe,
        [
            OsStr::new("serve"),
            OsStr::new("--socket"),
            socket.as_os_str(),
        ],
    );
    ensure_service_with(socket, &Expected::new(""), &starter, Some(&exe), times)?;
    Ok(Arc::new(RpcSettingsStore::open(
        socket,
        program,
        ClientTimes::default(),
    )))
}

/// Opens the settings of `program` over the service on `socket` and reads the value.
#[must_use]
pub fn connect(
    program: &ProgramName,
    socket: &Path,
    running: &Path,
    usr_bin: Option<&Path>,
    times: &SingleTimes,
) -> OpenSetting {
    let catalog = match catalog() {
        Ok(c) => c,
        Err(why) => return OpenSetting::unavailable(why),
    };
    match open_settings(program, catalog, socket, running, usr_bin, times) {
        Ok(settings) => read(&settings),
        Err(why) => OpenSetting::unavailable(why),
    }
}

/// Reads `fs.open.when-open` for `program` over the settings service of this person and gives the line to say, if there is one.
#[must_use]
pub fn line_for(program: &str) -> Option<String> {
    let name = ProgramName::new(program).ok()?;
    // the socket name of the person service: `socket_program(false)` of fs-settings-server (`settings`), the convention of fs-rpc
    let socket = fs_rpc::default_socket(SOCKET_PROGRAM)?;
    let running = std::env::current_exe().ok()?;
    let got = connect(
        &name,
        &socket,
        &running,
        system_bin(),
        &SingleTimes::default(),
    );
    Some(got.lines().join("\n")).filter(|s| !s.is_empty())
}

/// The settings of this person over their settings service, which is started when it is installed and not running.
#[derive(Clone, Copy, Debug, Default)]
pub struct SettingsService;

impl SettingsStart for SettingsService {
    fn open_line(&self, program: &str) -> Option<String> {
        line_for(program)
    }

    fn wanted(
        &self,
        word: Option<String>,
        program: &ProgramName,
        registry: &dyn ThemeRegistry,
    ) -> (Wanted, Option<String>) {
        self.wanted_among(word, program, &[], registry)
    }

    fn wanted_among(
        &self,
        word: Option<String>,
        program: &ProgramName,
        installed: &[String],
        registry: &dyn ThemeRegistry,
    ) -> (Wanted, Option<String>) {
        match (
            fs_rpc::default_socket(SOCKET_PROGRAM),
            std::env::current_exe().ok(),
        ) {
            (Some(socket), Some(running)) => {
                wanted_among(word, program, installed, &socket, &running, registry)
            }
            _ => (
                Wanted {
                    word,
                    ..Wanted::default()
                },
                None,
            ),
        }
    }

    fn frontend(&self, program: &ProgramName, installed: &[String]) -> Option<String> {
        let socket = fs_rpc::default_socket(SOCKET_PROGRAM)?;
        let running = std::env::current_exe().ok()?;
        crate::frontend_read::stored_over_service(
            program,
            installed,
            &socket,
            &running,
            &standard(),
        )
    }
}

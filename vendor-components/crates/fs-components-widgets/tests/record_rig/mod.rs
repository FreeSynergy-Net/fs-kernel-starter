//! A page for a view over records: a recording write port, silent overlays and a `MemoryScope` under the scope name `people`.
//!
//! Pattern: Test double (spy for the write port, null object for the overlays).

use std::sync::{Arc, Mutex};

use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteDone, WriteRefused};
use fs_components_core::menu::MenuLine;
use fs_components_core::page_scope::{MemoryScope, PageScope};
use fs_components_styles::StyleId;
use fs_components_words::Locale;

pub type Log = Arc<Mutex<Vec<String>>>;

struct Host {
    log: Log,
    refuse: bool,
}

impl FormWrite for Host {
    fn can(&self, _c: &str, _r: Option<&str>) -> bool {
        true
    }
    fn send(&self, _c: &str, _r: Option<&str>, _a: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Ok(WriteDone::default())
    }
    fn may_fire(&self, _g: Gesture<'_>, _r: Option<&str>) -> Result<(), WriteRefused> {
        if self.refuse {
            Err(WriteRefused::new("no-right"))
        } else {
            Ok(())
        }
    }
    fn fire(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        _a: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.log
            .lock()
            .unwrap()
            .push(format!("{} {}", gesture.trigger, record.unwrap_or("-")));
        Ok(WriteDone::default())
    }
    fn menu_lines(&self, record: Option<&str>) -> Vec<MenuLine> {
        self.log
            .lock()
            .unwrap()
            .push(format!("menu {}", record.unwrap_or("-")));
        vec![MenuLine::plain("person.edit".to_owned())]
    }
}

/// The overlays of a window that only note nothing: the menu opens elsewhere (`row_menu_flow` of the app).
struct Silent;

impl fs_components_core::overlays::Overlays for Silent {
    fn open_menu(&self, _r: fs_components_core::overlays::MenuRequest) {}
    fn ask(&self, _r: fs_components_core::overlays::AskRequest) {}
    fn toast(&self, _text: &str, _undo: bool) {}
}

pub struct Rig {
    pub mounted: Box<dyn BlincMounted>,
    pub scope: MemoryScope,
    pub log: Log,
}

/// `view` mounted over `input`; `refuse` = the host allows no command.
pub fn rig_over(view: &dyn BlincFormView, refuse: bool, input: FormInput) -> Rig {
    let (log, scope) = (Log::default(), MemoryScope::default());
    let again = input.clone();
    let ctx = DrawCtx::new(
        fs_components_core::form_view::PlaceInfo::default().with_option("scope", "people"),
        (StyleId::Admin, false),
        Arc::new(str::to_owned),
        Locale::english(),
        Arc::new(Host {
            log: Arc::clone(&log),
            refuse,
        }),
        Arc::new(move || again.clone()),
    )
    .with_overlays(Arc::new(Silent))
    .with_page_scope(Arc::new(scope.clone()));
    Rig {
        mounted: view.mount(input, ctx),
        scope,
        log,
    }
}

impl Rig {
    pub fn logged(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }

    pub fn chosen(&self) -> Option<String> {
        self.scope.chosen("people")
    }
}

//! The parts of the start of one window, opened by the link plan: first the modules its module `requires` (each after the modules it
//! needs), after the first read the module itself. Every part is asked for a way BEFORE the first one is started.
//!
//! Pattern: Builder (the table [`Links`] of the window grows part by part; a failed step drops what was opened).

use std::sync::Arc;

use fs_forms_run::{ChangeCounter, Coded};

use super::entries::Wire;
use super::held::attach_of;
use super::links::{Held, Links};
use super::process_way::{Opening, Say, Wish};
use super::session::Session;
use super::starter::StarterSources;
use super::watch::Identity;
use super::ways::{Ways, every_part_has_a_way, open_part};

/// A start under way: the ways of the build, what is open so far and the needs the catalogs cannot meet.
pub(super) struct Start {
    ways: Ways,
    pub opening: Arc<Opening>,
    pub links: Links,
    pub notices: Vec<Coded>,
}

impl StarterSources {
    /// Open the modules `module` needs. A need the catalogs cannot meet (missing, too old, cycle) is a notice and a line on stderr.
    ///
    /// # Errors
    /// `no-link-way` for any part of the start (then nothing was started); the code of a needed module that cannot be opened.
    pub(super) fn open_needs(&self, module: &str) -> Result<Start, Coded> {
        let (chain, findings) = self.modules.needed_by(module);
        let opening = Arc::new(Opening::default());
        let ways = self.ways(&opening);
        let parts = chain.iter().map(|k| k.name.as_str()).chain([module]);
        every_part_has_a_way(&self.link, parts, &ways)?;
        let mut notices = Vec::new();
        for finding in &findings {
            eprintln!("fs-starter: {}", finding.line());
            notices.push(finding.coded());
        }
        let mut links = Links::default();
        for part in chain.iter().map(|k| k.name.as_str()) {
            let hold = open_part(&self.link, part, &ways, &opening)?;
            links.put(part, Held::Plain(*hold), opening.end(part));
        }
        Ok(Start {
            ways,
            opening,
            links,
            notices,
        })
    }

    /// Open the module of the window. With `history` (the forms to watch, level 2) the connection also introduces `me` and watches,
    /// and the handle is a [`Session`]; without it the connection is only held.
    ///
    /// # Errors
    /// The code of the way that could not open the module.
    pub(super) fn open_module(
        &self,
        start: &Start,
        module: &str,
        me: Identity,
        history: Option<&[Wire]>,
        say: Say,
    ) -> Result<Held, Coded> {
        let counter = ChangeCounter::new();
        let attach = history.map(|forms| attach_of(module, me.clone(), forms, &counter));
        let with_history = attach.is_some();
        let wish = Wish {
            attach,
            say: Some(say),
        };
        start.opening.wish(module, wish);
        let opened = *open_part(&self.link, module, &start.ways, &start.opening)?;
        Ok(if with_history {
            let session = Session::new(opened, module, me, self.limits.time, counter);
            Held::Session(Arc::new(session))
        } else {
            Held::Plain(opened)
        })
    }
}

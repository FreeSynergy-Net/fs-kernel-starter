//! The parts of the start of one window, opened by the link plan: first the modules its module `requires` (each after the modules it
//! needs), after the first read the module itself. Every part is asked for a way BEFORE the first one is started.
//!
//! Pattern: Builder (the table [`Links`] of the window grows part by part; a failed step drops what was opened).

use std::sync::Arc;

use fs_forms_run::Coded;

use super::known::Known;
use super::links::{Held, Links};
use super::opening::{Opening, Wish};
use super::part::{Again, Opened, Part};
use super::starter::StarterSources;
use super::ways::{every_part_has_a_way, open_part};

/// A start under way: what is open so far and the needs the catalogs cannot meet.
pub(super) struct Start {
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
        self.plan_covers(&chain, module, &opening)?;
        let mut notices = Vec::new();
        for finding in &findings {
            eprintln!("fs-starter: {}", finding.line());
            notices.push(finding.coded());
        }
        let mut links = Links::default();
        for part in chain.iter().map(|k| k.name.as_str()) {
            let ways = self.ways_for(part, &opening);
            let hold = open_part(&self.link, part, &ways, &opening)?;
            let opened = Opened::of(*hold, &opening, part);
            let again = self.again(part, Wish::default());
            let shared = Arc::new(Part::open(opened, again));
            self.once.note(&shared);
            links.put(part, Held::Plain(shared));
        }
        Ok(Start {
            opening,
            links,
            notices,
        })
    }

    /// Whether the link plan reaches every part of the start of a window on `range`; nothing is opened. A range no module here
    /// fits is `Ok`: the window says that itself.
    ///
    /// # Errors
    /// `no-link-way` for the first part that has none.
    pub(crate) fn plan_reaches(&self, range: &str) -> Result<(), Coded> {
        let Ok((known, _)) = self.declared_entries(range) else {
            return Ok(());
        };
        let (chain, _) = self.modules.needed_by(&known.name);
        self.plan_covers(&chain, &known.name, &Arc::default())
    }

    /// Every part of the start (`chain`, then `module`) has a way in this build.
    fn plan_covers(
        &self,
        chain: &[&Known],
        module: &str,
        opening: &Arc<Opening>,
    ) -> Result<(), Coded> {
        for part in chain.iter().map(|k| k.name.as_str()).chain([module]) {
            every_part_has_a_way(&self.link, [part], &self.ways_for(part, opening))?;
        }
        Ok(())
    }

    /// Open the module of the window. `wish`: what its connection does besides standing (from level 2 on: introduce and watch).
    ///
    /// # Errors
    /// The code of the way that could not open the module.
    pub(super) fn open_module(
        &self,
        start: &Start,
        module: &str,
        wish: Wish,
    ) -> Result<Arc<Part>, Coded> {
        start.opening.wish(module, wish.clone());
        let ways = self.ways_for(module, &start.opening);
        let hold = open_part(&self.link, module, &ways, &start.opening)?;
        let opened = Opened::of(*hold, &start.opening, module);
        let part = Arc::new(Part::open(opened, self.again(module, wish)));
        self.once.note(&part);
        Ok(part)
    }

    /// How this window opens `part` once more. A service started then is never ended by the host: the first opening's guard is the one.
    fn again(&self, part: &str, wish: Wish) -> Again {
        let mut sources = self.clone();
        sources.end_started = false;
        Again {
            sources,
            part: part.to_owned(),
            wish,
        }
    }
}

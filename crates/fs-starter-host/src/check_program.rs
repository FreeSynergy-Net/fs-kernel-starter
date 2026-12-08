//! `--check-system`, one program: the `--check` match of every frontend its package lists, one result line each.
//!
//! Pattern: Adapter (the data package and the `--check` match in, lines of the report out).

use std::path::Path;

use fs_forms_run::{Command, session_locale};

use crate::check_report::{Report, Subject, Verdict, val};
use crate::check_sources::findings;
use crate::layouts::Layouts;
use crate::sources::StarterSources;

/// One program: every `[[frontend]]` of its package is matched on its own (one result line each, with `frontend=ID`); a folder
/// that lists none (a bare `forms/` folder, one file) is matched once, as before.
pub(crate) fn check_program(name: &str, dir: &Path, sources: &StarterSources, r: &mut Report) {
    let ids: Vec<String> = match crate::package::read(dir) {
        Ok(Some(p)) => {
            // what the start would refuse is not called checked
            if let Err(why) = crate::identity::of(dir, &p.program, sources.modules().places()) {
                let line = format!("program-refused program={} why={}", val(name), val(&why));
                r.say(Verdict::Red, &line);
                return;
            }
            p.frontends.into_iter().map(|f| f.id).collect()
        }
        Ok(None) => Vec::new(),
        Err(e) => {
            r.say(
                Verdict::Red,
                &format!("program-unreadable program={} why={}", val(name), val(&e)),
            );
            return;
        }
    };
    let layouts = match Layouts::of(dir, sources.modules().places()) {
        Ok(layouts) => layouts,
        Err(why) => {
            let line = format!("program-refused program={} why={}", val(name), val(&why));
            r.say(Verdict::Red, &line);
            return;
        }
    };
    if ids.is_empty() {
        check_frontend(&Subject::new(name, ""), dir, &layouts, sources, r);
    }
    for id in &ids {
        check_frontend(&Subject::new(name, id), dir, &layouts, sources, r);
    }
}

/// The `--check` match of one frontend; the lines name it when it is named.
fn check_frontend(
    who: &Subject<'_>,
    dir: &Path,
    layouts: &Layouts,
    sources: &StarterSources,
    r: &mut Report,
) {
    let words = ["--check", "--description", &dir.to_string_lossy()].map(String::from);
    let Ok(Command::Check(c)) = fs_forms_run::parse(&words) else {
        r.say(
            Verdict::Red,
            &format!(
                "program-unreadable program={} why=\"words\"",
                val(who.program)
            ),
        );
        return;
    };
    match layouts.found(&c.extends, who.frontend.unwrap_or_default()) {
        Err(e) => {
            let line = format!("program-unreadable {who} why={}", val(&e.to_string()));
            r.say(Verdict::Red, &line);
            if let Some(line) = layouts.no_frontend(&e, &session_locale()) {
                eprintln!("{line}");
            }
        }
        Ok(view) => {
            let mut red = false;
            for f in findings(&view.sources, sources) {
                red |= f.is_red();
                f.report(who, r);
            }
            if !red {
                r.say(Verdict::Ok, &format!("program-checked {who}"));
            }
        }
    }
}

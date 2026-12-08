//! `--check-system`, one program: the `--check` match of every frontend its package lists, one result line each.
//!
//! Pattern: Adapter (the data package and the `--check` match in, lines of the report out).

use fs_forms_run::{Command, session_locale};

use crate::check_sources::{Finding, findings};
use crate::check_system::{Report, Verdict, val};
use crate::layouts::Layouts;
use crate::sources::StarterSources;

/// One program: every `[[frontend]]` of its package is matched on its own (one result line each, with `frontend=ID`); a folder
/// that lists none (a bare `forms/` folder, one file) is matched once, as before.
pub(crate) fn check_program(name: &str, dir: &str, sources: &StarterSources, r: &mut Report) {
    let path = std::path::Path::new(dir);
    let ids: Vec<String> = match crate::package::read(path) {
        Ok(Some(p)) => {
            // what the start would refuse is not called checked
            if let Err(why) = crate::identity::of(path, &p.program, sources.modules().places()) {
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
    let layouts = match Layouts::of(path, sources.modules().places()) {
        Ok(layouts) => layouts,
        Err(why) => {
            let line = format!("program-refused program={} why={}", val(name), val(&why));
            r.say(Verdict::Red, &line);
            return;
        }
    };
    if ids.is_empty() {
        check_frontend((name, dir), &layouts, "", sources, r);
    }
    for id in &ids {
        check_frontend((name, dir), &layouts, id, sources, r);
    }
}

/// The `--check` match of one frontend (`""`: the one the folder has); the lines name it when it is named.
fn check_frontend(
    (name, dir): (&str, &str),
    layouts: &Layouts,
    frontend: &str,
    sources: &StarterSources,
    r: &mut Report,
) {
    let words = ["--check", "--description", dir].map(String::from);
    let Ok(Command::Check(c)) = fs_forms_run::parse(&words) else {
        r.say(
            Verdict::Red,
            &format!("program-unreadable program={} why=\"words\"", val(name)),
        );
        return;
    };
    let who = if frontend.is_empty() {
        format!("program={}", val(name))
    } else {
        format!("program={} frontend={}", val(name), val(frontend))
    };
    match layouts.found(&c.extends, frontend) {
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
                match f {
                    Finding::Red(l) => {
                        red = true;
                        r.say(Verdict::Red, &format!("{who} {l}"));
                    }
                    Finding::Yellow(l) => r.say(Verdict::Yellow, &format!("{who} {l}")),
                    Finding::Checked(m, v, forms, commands) => r.say(
                        Verdict::Ok,
                        &format!(
                            "source-checked {who} module={m} version={v} forms={forms} commands={commands}"
                        ),
                    ),
                }
            }
            if !red {
                r.say(Verdict::Ok, &format!("program-checked {who}"));
            }
        }
    }
}

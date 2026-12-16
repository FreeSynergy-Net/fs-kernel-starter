//! SN-8: the view names the value kind and carries the write ruling of its scope; a bot never sees a human-only key.
mod support;

use fs_kernel_decision::{Ruling, Why};
use fs_settings::{Actor, InScope, ScopedView, SettingEntry, Surface, Unasked, WriteScope};
use fs_settings::{MemoryStore, SettingsView};
use fs_types::contract_name::CheckedName;
use support::open;
use support::write::own_scope;

fn answers(view: &ScopedView) -> Vec<(&SettingEntry, Vec<String>)> {
    view.groups()
        .iter()
        .flat_map(fs_settings::ScopedGroup::entries)
        .map(|entry| {
            let said = match entry.writable().ruling() {
                Ruling::Yes(()) => vec!["yes".to_owned()],
                Ruling::No(reasons) => reasons.iter().map(|r| r.code().to_string()).collect(),
                Ruling::Nothing => vec!["nothing".to_owned()],
                Ruling::NotYet(_) => vec!["not-yet".to_owned()],
            };
            (entry, said)
        })
        .collect()
}

#[test]
fn the_ruling_is_the_one_of_the_view_and_its_scope() {
    let store = MemoryStore::new();
    let settings = open("tasks", &store);
    let own = Surface::own(&settings);
    for scope in [own_scope(), WriteScope::Global] {
        let view = ScopedView::of(&InScope::new(&own, &scope), None, Some("fs.look.style"));
        let all = answers(&view);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].0.kind().as_str(), "choice");
        assert_eq!(all[0].1, ["yes"]);
    }
    let claimed = Surface::new(&settings, Actor::Person);
    let view = ScopedView::of(
        &InScope::new(&claimed, &WriteScope::Global),
        None,
        Some("fs.look.style"),
    );
    assert_eq!(answers(&view)[0].1, ["settings.no-right"]);
    let nobody = ScopedView::of(&Unasked(settings.catalog()), None, Some("fs.look.style"));
    assert_eq!(answers(&nobody)[0].1, ["nothing"]);
}

#[test]
fn a_bot_gets_no_human_only_entry_and_the_old_shape_follows() {
    let store = MemoryStore::new();
    let settings = open("tasks", &store);
    let bot = Surface::new(&settings, Actor::Bot);
    let view = ScopedView::of(&InScope::new(&bot, &WriteScope::Global), None, None);
    let seen = answers(&view);
    assert!(!seen.is_empty());
    assert!(
        seen.iter()
            .all(|(entry, _)| !entry.declaration().human_only)
    );
    let old = SettingsView::from(&view);
    assert_eq!(old.groups.len(), view.groups().len());
}

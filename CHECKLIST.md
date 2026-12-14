# Open work – fs-kernel-starter

These are the open items for this repo, moved here from the program checklist.

- [ ] README describes the target instead of the current state; rewrite it to the real state.
- [ ] Host answers the settings contract itself, so an installed settings module is never asked; hand the contract to the module and drop the host adapter.
- [ ] Setting names show as raw keys; the words exist in starter texts but the rows do not read them.
- [ ] Labels of the framework's settings come from whoever declares them.
- [ ] Light/dark is ONE key, `fs.look.scheme` (the settings side), and the running window follows it live (`SettingsStart::open_look`, `Sources::look_settings`): on `unreviewed/look-scheme-fs-kernel-starter`; before landing remove the DEV-ONLY `[patch]` lines, pin the new components and forms tags, and make `tests/pins.rs` green again; then prove it with the installed package (a change in fs-settings re-styles a running window).

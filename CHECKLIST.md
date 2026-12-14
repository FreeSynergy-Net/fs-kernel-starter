# Open work – fs-kernel-starter

These are the open items for this repo, moved here from the program checklist.

- [ ] README describes the target instead of the current state; rewrite it to the real state.
- [ ] Host answers the settings contract itself, so an installed settings module is never asked; hand the contract to the module and drop the host adapter.
- [ ] Setting names show as raw keys; the words exist in starter texts but the rows do not read them.
- [ ] Labels of the framework's settings come from whoever declares them.

## Reference actions (IO-3 follow-ups)

- [ ] N1: texts (word ids, en + de as text data) for the refusal codes ref-kind-unknown, ref-module-not-admitted, ref-record-unserved, ref-nothing-allowed, ref-action-not-offered, before IO-2 shows them.
- [ ] N2: the type-to-module mapping lives in the program description `[[type]]` rows AND in the modules' `[[kinds]]`; derive one from the other, or check that they agree.
- [ ] N3: `Refusal` of ReferencedActions should implement the Why trait when it is touched.
- [ ] N4: at the fs-interfaces 0.7.0 pin, add a doc line: the `may` of the form wire is the per-row key list, not RightsRules::may (now `decide`).
- [ ] No tag or publish of a starter that calls ReferencedActions before an end-to-end test against a real door (Package single-record) exists (IO-2).

## Settings, themes and frontend choice

- [ ] S-1: a settings-backed `Preference` replaces `NoPreference` (shell.rs): the starter reads the frontend choice from `fs.shell.frontend` and the look from `fs.look.*`. Acceptance: installed package, change the setting, the next start uses it, proven by a test.
- [ ] The offer list of `fs.shell.frontend` is empty (an empty frontend list is passed to `catalog_with_look`): fill it from the installed frontends.
- [ ] The starter reads `fs.look.color-scheme`, but settings write `fs.look.scheme`: one key (owner: components, see its checklist); the window host needs `--color-scheme`.
- [ ] Proof per style from the installed package: a test showing that choosing a style changes what the window draws (not only the log line).
- [ ] Name which program reads the settings `fs.shell.week-start`, `fs.shell.refresh-ms` and the icon-set, font, motion and sound look settings; settings nobody reads are removed or wired.
- [ ] First start of the person in a window: the forms host cannot open a form a module owns (`me`, "This is you") without a program description; needs a way in fs-forms-run, then `WindowPending` becomes a real question (card for the forms repo).
- [ ] First start: after `me.create`, the name comes as `person.profile.create describes=me` (optional chain of the profile-name form); not built here.
- [ ] First start: check the real form `me` of fs-module-person 0.6.4 and the in_person stamp of the door against a real service (only fakes are tested).
- [ ] First start: after the confirm, the OPTIONAL display-name step is a described first-act workflow drawn by the people frontend and opened by the starter; no code here.
- [ ] First-start window (rest): the starter has no `WindowOwner` (needs `HostWindows` with `Descriptions`, `Surfaces` after the Blinc loop starts, `Catalog`, `Repaint`) and no `Modules::provider` (needs a `Module` over the held connections of the sources: `records`, `connect` with `Link`); the step runs BEFORE the window loop starts. Compose them, then call `FirstStep::run_window` with `MeWindow` instead of `WindowPending` in `window_step` (the objects and tests are in `first_start/window_*`), and make the waiting modules an owned `Waiting + Send + Sync` (today `ServiceWaiting` borrows the sources).

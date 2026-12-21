# Open work – fs-kernel-starter

These are the open items for this repo, moved here from the program checklist.

- [x] 16.12. GPU preflight and graphics failure text (strategy order, Windows HD 4000 crash): adapter lines + summary before the window, `Exit::GRAPHICS` (4) and a sentence instead of panic 101, patterns as data; branch `unreviewed/starter-gpu-preflight`.
- [ ] 16.12. Card (not now): a GPU-less / software path for the window. Needs the window toolkit to offer a non-DX12 route on Windows (today `adapter_choice.rs` tries DX12 only) or wgpu 30; see the report of this branch. Owner: Blinc/components upstream, then the preflight data (`graphics.toml` needs) follows.
- [ ] 16.12. WIN-HOST slice 4 (places object; advisors' joint YES): a Windows USER frontend level (`<LocalAppData>\FreeSynergy\frontends`, always `LocalUnchecked`, never Packaged); today `XdgManifests::user` is `None` on Windows because `XDG_DATA_HOME`/`HOME` are unset. Not now (advisors, 16.12.).
- [ ] 16.12. N1 (owner fs-rpc, card there): the Windows `run_dir` fallback to `temp_dir()` (`transport/windows.rs`) goes; the places object returns `None` and the caller decides. Pointer only: the change is in fs-kernel-rpc.
- [ ] README describes the target instead of the current state; rewrite it to the real state.
- [ ] Host answers the settings contract itself, so an installed settings module is never asked; hand the contract to the module and drop the host adapter.
- [ ] Setting names show as raw keys; the words exist in starter texts but the rows do not read them.
- [ ] Labels of the framework's settings come from whoever declares them.

## Reference actions (IO-3 follow-ups)

- [ ] N1: texts (word ids, en + de as text data) for the refusal codes ref-kind-unknown, ref-module-not-admitted, ref-record-unserved, ref-nothing-allowed, ref-action-not-offered, before IO-2 shows them.
- [ ] N2: the type-to-module mapping lives in the program description `[[type]]` rows AND in the modules' `[[kinds]]`; derive one from the other, or check that they agree.
- [ ] N3: `Refusal` of ReferencedActions should implement the Why trait when it is touched.
- [x] 2026-12-15: delete the starter catalog copy of `fs.look.font` (components 0.8.1 declares fs.look.font/style/scheme/compact/zoom); the starter keeps theme, color-scheme, icon-set, motion, sound.
- [ ] pins test: remove the known exception for fs-trusted-path 0.6.7 once person 0.7.3 is on trusted-path 0.7 (the dev block itself is gone, 2026-12-15).
- [x] 2026-12-15: starter pinned onto forms v0.9.0 / components v0.8.1 (window host reads the 0.9.0 description words). Open: dev-graph holds a second fs-trusted-path 0.6.7 through fs-person-service v0.7.2 (asks ^0.6.0); needs person 0.7.3 on trusted-path 0.7; setting is now tag v0.9.0 (done 2026-12-15).
- [ ] N4: at the fs-interfaces 0.7.0 pin, add a doc line: the `may` of the form wire is the per-row key list, not RightsRules::may (now `decide`).
- [x] 2026-12-16: No tag or publish of a starter that calls ReferencedActions before an end-to-end test against a real door (Package single-record) exists (IO-2). The door of `tests/installer_door.rs` is a test module process with the rules of fs-module-packages (`expect: required`), not that service itself.
- [x] 2026-12-16: the forms port `ReferencedActions` on the host (install/uninstall with the shown set and `expect`, "Open" for an installed program, names of `[[type]]` records); picture proof in a throwaway container at 800x500 (confirm step with a stand-in packages module).
- [ ] 16.12. A module run as a process gets no read link to the modules it needs (`requires` catalog): fs-module-packages answers "catalog unreachable", so no install can run over the process way. Owner: fs-kernel-service-shell / fs-module-packages, host side follows.
- [ ] 16.12. The referred reads (`may`, single record) run on the drawing thread within the read budget; move them off it. The detail page is clipped at 800x500 until scrolled, and a long reason line is cut (fs-kernel-forms).
- [ ] 16.12. N3: the reason sentence of the module (why no install is offered) reaches the person in English in both languages: the host reads the plain value, not the wire's text map. Owner: the host (read the text map of `reason`).
- [ ] 16.12. A removal is asked with the words "<command> brings nothing else": fs-kernel-forms needs a plain question for a command that removes; the list of an install likewise wants its head to say "installs" and name the record.
- [ ] 16.12. N1: `HostActions` applies to every `[[type]]`, but `state`, `with` and `reason` are words of `Package`: an object per type when a second one comes.
- [ ] 16.12. `common.open` and `common.install` belong to the one shared text set, not to the starter's texts.
- [ ] 16.12. Live run in a throwaway account before the next tag: press yes, polkit, the package is there, refusal and cancel said as sentences, window not frozen (advisor T5, waits for the module link above); double click on fs-files and fs-people with a pointer (T6).

## Refused window (16.12.2026)

- [x] 16.12. K2: a refused window is shown on the screen when there is no terminal (message box / desktop notification).
- [ ] Card: `host-gpu-failed` without a terminal is also invisible; tell it through the same `Teller`.
- [ ] Card: move the system ways into the A2 system adapter of `fs-notification` (needs a way to show parameters that are not private), so every program has them.
- [ ] Card: try on a real Windows machine: double click and Start menu show the box; a start from a shell does not.
- [ ] N7: the Windows message box waits for OK with no limit, so a session without a person (service, scheduled task) would hang: ask first whether the session is interactive.
- [ ] N8: a Linux desktop may read the notification body as markup: escape the values (the adapter names come from the driver).

## First start (T4, 16.12.2026)

- [ ] The name field of the first-start window has no focus when the window opens (forms; Tab needed).
- [ ] "This field is required." stays visible while the name is typed (forms).
- [ ] After the confirm the window title stayed "Set up this installation" (forms).
- [ ] First-start log: settings `store-unreachable` lines before "me" exists, `remember-unavailable` at start, one doubled prefix `fs-starter: fs-starter: hold`.

## Settings, themes and frontend choice

- [ ] S-1: a settings-backed `Preference` replaces `NoPreference` (shell.rs): the starter reads the frontend choice from `fs.shell.frontend` and the look from `fs.look.*`. Acceptance: installed package, change the setting, the next start uses it, proven by a test.
- [x] 2026-12-16: The offer list of `fs.shell.frontend` is empty (an empty frontend list is passed to `catalog_with_look`): fill it from the installed frontends. (the settings the look is read from get the package's frontends; the frontend read already had them)
- [x] 2026-12-16: a `fs.shell.frontend` (and `fs.look.*`) value in the PROGRAM layer is followed at the start: the starter reads its own keys of the one started program over `manage()`, read only (`own_keys.rs`); unit tests and a container run with fs-installer 0.0.1. Not a proof of which program asks. Pointer: fs-module-setting must name the starter as a second reader when it narrows `manage()` (V1).
- [ ] Card (16.12.): the settings page offers the frontends of the installed manifests only (`frontends/<program>/<id>.metainfo.xml`, fs-module-setting `installed:frontend`), for all programs together, and by id. A program without manifests (fs-installer 0.0.1) offers none of its own. Owners: packaging (fs-blueprint) ships the manifests; fs-module-setting offers per program, names from the form titles (text objects).
- [ ] Card (16.12.): the start line `package ... (opens: X)` names the standard frontend even when the stored choice opens another one.
- [x] 2026-12-16: The starter reads `fs.look.color-scheme`, but settings write `fs.look.scheme`: one key (owner: components, see its checklist); the window host needs `--color-scheme`.
- [ ] Proof per style from the installed package: a test showing that choosing a style changes what the window draws (not only the log line).
- [ ] Name which program reads the settings `fs.shell.week-start`, `fs.shell.refresh-ms` and the icon-set, font, motion and sound look settings; settings nobody reads are removed or wired.
- [ ] First start of the person in a window: the forms host cannot open a form a module owns (`me`, "This is you") without a program description; needs a way in fs-forms-run, then `WindowPending` becomes a real question (card for the forms repo).
- [ ] First start: after `me.create`, the name comes as `person.profile.create describes=me` (optional chain of the profile-name form); not built here.
- [ ] `fs-starter me --only-modules DIR --name NAME`: a process-level test with a fake `person` module (the real `person.me.create` with its `name` argument over the socket); today only fakes of the door are tested.
- [ ] First start: check the real form `me` of fs-module-person 0.6.4 and the in_person stamp of the door against a real service (only fakes are tested).
- [ ] First start: after the confirm, the OPTIONAL display-name step is a described first-act workflow drawn by the people frontend and opened by the starter; no code here.
- [ ] First-start window: acceptance by a real launch loop run (person service + window) in run 5; not verified here.

## Cards of 14.12.2026 (run-5 proof, advisor rows, L5)

- [ ] K1 (advisor; re-dated from 0.0.28 to 0.7.0): the first-start need `person@=<installed version>` is a tautology: take the accepted range from what the host is built against (as data) and refuse an installed person outside it with a named notice.
- [ ] Process-level test of the first act: a fake `person` module as a separate process (form `me`, 0 rows) proves `first_act` end to end; today the positive test uses a fake door with the real records because a linked build births `me` itself.
- [ ] Remove the duplicate `fs-person-service` (0.5.0 and 0.6.1) from the dev-dependencies.
- [ ] Prove the first-start window in a real launch loop with the installed (process-model) person module: form drawn, repaint, menus and keys, theme swap, Cancel lets the program window follow, closing the launch window ends the run.
- [x] A module that stays Refused (not-ready, status 503) must say why in the log (catalog in the run-5 proof gave no reason). (14.12.2026: every refusal line carries form, source, kind, status and reason since 0.0.28; module service output goes to `<state>/freesynergy/logs/<module>.log` since 0.0.29; run 8 showed the catalog door line there.)
- [ ] FS-1: the yes/no words of the first-start step are text objects per locale.
- [ ] FS-2: the release note says that the first-start window path is not proven in a real launch loop until the proof above is done.
- [ ] FS-3: the waiting modules come from `requires` (data), not from a list in code.
- [ ] FS-4: `Reply::of` is visible to its module only.
- [ ] FS-5: a start that fails because of a crash and a start that fails with `owner-no-me` look the same in one log line; tell them apart by the module's own `owner-no-me` exit.
- [ ] N2: refuse `me` as a program name. N3: `Started.module` is a typed name.
- [ ] FW-1: `waiting.start` runs on the UI thread; move it off. FW-2: the person records must be connected before the window opens (state it in the CHANGELOG).
- [ ] Live repaint: `LookFollow` applies off the UI thread and asks for no redraw; prove end to end and in an installed package.
- [ ] S-1b: M1 write through `Surface::writable` and `save_writable` (no `Settings::save`, no allow row); K1 test ThisProgram accepted and bot refused; N1 reap the child; the switch grace time (`READY_GRACE`, 1.5 s) as data (`fs.shell.switch-ready-ms`) and off the UI thread; K2 no switch for `--picture`, `--steps`, `--sample-data` runs; one checked frontend name type beside `FrontendRef`; no program declares an alias yet (fs-calendars `calendar-week` to `calendar`).
- [ ] L5 / SECURITY C-1 (P3): hand the attested seat in link mode: per maker `Composition::with_attested(key, Attested::Module(ProviderName))` (the key the root knows) and for the window link `Attested::Program` only from `Identity::Installed` (`Local`, `Borrowed`, `Nameless` give none); convert the program name once at the edge to `fs_interfaces::module::ProgramName`. Waits for the rpc door (P2).
- [ ] V1 (L5 decision D1): the starter starts each module service under its own operating-system user (systemd `User=` or `DynamicUser`, sysusers.d; a service account on Windows); the installer packages create that user; a kit row proves that a service of one module cannot read another module's data folder. Until then socket mode gives no module seat and `person.facts` is refused there.

## Cards of 14.12.2026 (run-8 proof, 0.7.0 line)

Open items for 0.7.0 stay `[ ]` until the 0.7.0 branch has landed.

- [ ] N4 (check-system): a module that answers not-ready forever stays yellow forever; add a time limit or a notice after which it is named (and turns red or says so).
- [ ] Module-kit row (owner: module kit): a fresh empty module (nothing read yet) must not make the host check red.
- [ ] `NOT_READY` constant in fs-interfaces `kinds.rs` (owners: fs-interfaces and the module repos); the starter's one `not-ready` word then uses it.
- [ ] Catalog service: log its refusals on stderr with the reason (owner: fs-module-catalog); run 8 shows only the door line.
- [ ] `CommandStarter` output option in fs-rpc (owner: fs-rpc): `LoggedStarter` repeats the spawn code; one option on the starter instead.
- [ ] The log header line `# <time> start module=<m> pid=<n>` shows the pid after the spawn, not before it.
- [ ] Level-2 watch path in fs-forms-run must read the change counter (`watch.rs`, `watch_resume.rs`); the starter's ready path is fixed by `reload_into`, the watch path is a card for the forms repo.
- [ ] Retry prints about 30 read lines per 60 s while a module waits; one line per change of state.
- [ ] Module logs hold only the start line: no per-call lines and no group branch line (`started without a way to the people`) in `group.log`.
- [ ] Names read kind: an honest install line (once it ships).
- [ ] First window (owner: components): Tab, Ctrl+T, F10, the menu and the theme swap work in the first-start window.
- [ ] Run-8 open findings, other owners: the `me` form shows the raw id `person.cmd.me-create` as title and has no input field (C2, person/forms); the settings window did not redraw after the first start although the data arrived (starter side fixed in step 6 of the 0.7.0 line; real-window proof pending run 9).
- [ ] `fs-tasks` has no `/usr/bin/fs-tasks` link until 0.0.19 (release pin bump, owner fs-tasks).
- [ ] Windows MSI: ship a copy `fs-<name>.exe` of `fs-starter.exe` as launcher shim (owner fs-blueprint `package_msi.rs`); deb builder: add the launcher link.
- [ ] `tests/sample_data.rs` line 242: `move` is Refused (locked); the writing column belongs to forms/catalog (owner forms; tag gate).
- [ ] Tag gates for starter 0.7.0: registry pins without `[patch]`, pinned repos tagged first, then the starter last.
- [ ] K1 gate, CI half (owner C4/C5, in fs-tool-release): the release job also runs `cargo tree -e features -i fs-starter-host` on the shipped binary graph and is red if `test-support` appears (the manifest half is `crates/fs-starter/tests/test_support_gate.rs`).
- [ ] W-1 / N1 (SECURITY, FULL review before V1; owner fs-rpc, with a card there): Windows pipe names are global (the cause of the run 7/8 test isolation trouble). Production pipe per user SID and/or owner-only DACL plus `FILE_FLAG_FIRST_PIPE_INSTANCE`; the client verifies the identity of the server (a squatter that creates the pipe first must be refused).
- [ ] V1: one operating-system user per module service (see the V1 line above); the first-start module-seat proof depends on it.
- [ ] Release pins: forms and the Blinc crates of components are git by tag with a four-name `[patch]` (Cargo.toml); drop it and move to registry versions when forms and components are served. Dev-only second copy of `fs-settings-rpc` through the unserved `fs-setting-service` (tag v0.9.0).
- [x] 16.12. `--check-system` reads a scoped form (`ai-settings@1.0`, whose scope is the id of the actor) WITHOUT a scope, so a healthy person module shows `module-down ... form-source-unknown-scope` (red, a false positive; found by C2's real run with `--only-modules`): skip scoped forms, or probe them with a sample scope, or the module answers an empty list; decide with the module owners. Done 16.12.: skipped and named `check-skipped scoped form` (yellow); sample-scope probe still open below.
- [ ] 16.12. `--check-system`: probe a scoped form with a clearly-sample scope once `forms.json` can name the scope kind (an actor id); needs a declaration field in the module contract first.
- [x] 2026-12-16: the sample road (`--sample-data`) follows choices and skips `reads_nothing` sources: it shares the `Wires`/`Followed` of the real road (idle at start, `rescope` reads with `Want::scoped`), so the detail pane gets the chosen id and the members pane only the chosen group (found by C2's probe of fs-groups and fs-people).
- [ ] 16.12. The name RULE belongs to the person module (it decides `me.create`): the starter keeps only "not empty" and shows the module's refusal text instead of its own length/control-char rule (`PersonName` in `first_start/birth.rs`: reduce or move later).
- [x] 16.12. window start with `--modules DIR` / `--only-modules DIR` (real data in a window, C2's request); done 16.12. Open: a real-window run against a real module service (picture or window) by C2.
- [ ] 16.12. SECURITY before V1: `--modules` / `--only-modules` load a folder as trusted "bundled" without an ownership check: a dev/permit-profile switch in a packaged starter, or refuse folders others can write; plus one end-to-end `me` run against a real person service before fs-people is shown with it. Now also covers windows showing real persons (`--modules` / `--only-modules` on a window start).
- [ ] 16.12. `me` through a real person service is not proven end to end (a human at a terminal is needed: the human-only door must not be faked); a process-level test with a fake `person` service in a pseudo-terminal is allowed only if the test is the human's input by construction (advisor decision first).
- [x] 16.12. C-6 (advisor 2): `look_registry.rs` `kind_of` asks `ThemeKind::from_key` of the styles crate instead of its own `match`; done 16.12.
- [ ] 16.12. R2 (advisor 1 / card C-2 of advisor 2): drop `fs-components-kanban` from the starter. BLOCKED on fs-kernel-forms: `fs_forms_run::Records` returns `fs_components_kanban::Answer` (records.rs, v0.10.0) and fs-forms-run asks the refusal text as `<component>.refused.<code>`; the starter can only move to `RequestAnswer` and its own text id after forms R2 (kanban `Answer` uses -> `fs_kernel_decision::RequestAnswer`, host-owned refusal word id). Then: held.rs:19, sources/outdated_words.rs:104, the Cargo.toml line, tests (sample_data, sources_several, sources_session), `tests/pins.rs:84`.
- [x] 2026-12-16: cold first window start: the wait for a starting module service is `Limits::start` (data, default 30 s) with the ready signal of fs-rpc; tests `cold_start_ready`, `cold_start_late` (card of C2).
- [ ] 16.12. `Limits::start` (and `time`) become a setting `fs.starter.*` read through the settings road (declared in `crates/fs-starter/catalog/settings.toml`); today the shipped default of `Limits` is the data. The poll step inside the wait (fs-rpc `POLL`) is fs-rpc's: a card for fs-kernel-rpc if it should be data too.
- [ ] 16.12. Leftover services: a window start asks the settings service through `open_settings` (`open_setting.rs:173-181`, `CommandStarter` `serve --socket S`) and nothing ends it, and the settings service (and the person service it starts) has no idle end, so a test host with `XDG_RUNTIME_DIR` in a `/tmp` tempdir (for example `tests/sample_window.rs`) leaves `settings/service serve --socket /tmp/.tmpX/...` processes that nobody can reach any more (314 found, up to 50 h old). Proposal: the tests end what they start (stop by the socket before the tempdir goes) AND the settings module gets an idle end (`Serving::with_idle_timeout`, like the modules `MODULE_IDLE`); the lifetime rule of the starter stays. The line `hold module=X detached` is only the window letting go of its connection, not a leftover.
- [ ] 16.12. N1 (advisor): a cold start that waits shows "starting module <name>" in the window status (not a silent wait of up to `Limits::start`).
- [x] 2026-12-16: tests that start a service use `support::runtime::Runtime` (a folder below `XDG_RUNTIME_DIR` or `CARGO_TARGET_TMPDIR`, ends its services by socket before it goes); `sample_window`: 4 orphans per run before, 0 after. Open: the unit tests in `src/` and the tests that only claim a place (`instance.rs` claims) still use `tempfile::tempdir()` in /tmp (small files, no service).
- [ ] 16.12. The settings service (and the person service it starts) needs an idle end (`Serving::with_idle_timeout`): card in fs-module-setting (owner C1/controller), not here.
- [ ] 16.12. `tests/support/inproc.rs` keeps its runtime folder in a `static OnceLock<TempDir>` that is never dropped: one empty folder (and `reads.log`) per test binary stays under `XDG_RUNTIME_DIR` (before: in /tmp); end it with an `atexit`-free guard (a per-test `InProc` folder) or clean it in the helper.

## Forms 0.13.0 pin (16.12.2026)

- [x] 17.12. Builds only once fs-module-setting is released for fs-kernel-components 0.11.0; then `cargo update` the settings crates, move the `fs-setting-service` tag and the lock expectations in `crates/fs-starter/tests/pins.rs`.
- [ ] Entering a folder by double click: the starter side (`Writer::open_scope`) is done and fs-module-files 0.2.0 offers `files.list`; only `trigger = "open"` in fs-files is missing.

## Cold start and smoke (21.12.2026)

- [ ] 21.12.2026 COLD-START setting key: the bound of the cold-start wait lives in shipped data (`crates/fs-starter-host/data/cold-start.toml`); a changeable per-person value (`fs.shell.cold-start-answer` or like) needs the key declared in the scaffold settings (`packaging/scaffold/catalog/settings.toml`, `fs_starter::SETTINGS_TOML`) AND a read before the first module connection. The settings module is itself a module service, so its own cold start must use the shipped data (no chicken and egg). Decision for the advisors, not taken here.
- [ ] 21.12.2026 SMOKE-WIN, part 1 (this repo, needs a decision: a new word of the CLI contract): the smoke job starts every binary once with the SAME arguments on Linux and Windows and cannot name a path. No path-free headless check of a description exists (`--check-system` asks the modules of the machine and started real services in a test run; `--check --description PATH` needs a path). Add one word, e.g. `--check-shipped`: matches the description the package installs (`SETTINGS_DESCRIPTION`, found from the system places on every OS) headless, with `--sample-data`, exit 0 only when it matches. Touches `fs-starter` `words.rs` (closed set of words) and `fs-starter-host`.
- [ ] 21.12.2026 SMOKE-WIN, part 2 (after part 1): in `.github/workflows/release.yml` add `smoke-args: --check-shipped` to the `with:` block. The caller is hand-written, not generated; the input `smoke-args` already exists in the shared workflow (`fs-tool-release/.github/workflows/release.yml`, passed to `_release-windows.yml` and `_release-linux.yml`, run by `fs-tool-release/actions/smoke/smoke.sh`, one `$smoke_args` for every binary and platform). No change in fs-tool-release is needed.

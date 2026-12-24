# FreeSynergy starter

The starter is the host that opens the window of a program from its description, without building the program. A program is data (a scaffold, forms, texts); the starter owns what every program shares (single instance, update hook, look and settings, first start of the person, the checks) and hands everything else to the window host `fs-forms-run` and to the modules, which run as services. Written with help from Claude (AI). Licensed under MIT OR Apache-2.0.

Version 0.15.8 (version = tag; see [CHANGELOG.md](CHANGELOG.md) and [RELEASE-NOTES.md](RELEASE-NOTES.md)).

## Crates

1. `crates/fs-starter`: the library (words, server gate, frontend pick, look settings, exit codes) and the settings it declares as data (`catalog/settings.toml`).
2. `crates/fs-starter-host`: the host and the binary `fs-starter`.
3. `crates/fs-starter-gpu`: the graphics preflight and the graphics failure notice (the only crate that uses wgpu).

## Use

1. `fs-starter NAME`, `fs-starter --program NAME` or a link `fs-NAME` opens an installed program; `fs-starter ./PATH` opens a description folder or file.
2. `--new-instance` opens one more window; without it a second start hands its words to the running window.
3. `--sample-data` draws a window from test data held in the process (no service, nothing written); `--picture FILE.png` draws to a picture.
4. `fs-starter me` sets up the one person of the installation (first start, at a terminal).
5. `--check-system`, `--check-shipped`, `--list-commands` and `--list-refusals` report what is installed and whether it runs.
6. `fs-starter --help` is the full list; it is the source of truth for the words.

## Known limits

1. Windows: the host starts no module service yet; programs with modules do not run there. Sockets and heartbeat borders are not tested there.
2. MCP is off; `fs-starter mcp --as ACTOR` ends with `mcp-disabled`. The bridge, when it comes, reads through a seat narrowed to the AI and writes nothing; the narrowing is attribution, not a boundary (one operating-system user per process is the boundary).
3. The open cards of this repo are in [CHECKLIST.md](CHECKLIST.md).

## Tests

`cargo test -p fs-starter-host`. The end-to-end test `what_fs_blueprint_new_writes_is_accepted_by_the_host` is `#[ignore]`d; run it with `FS_BLUEPRINT_BIN=<built fs-blueprint> cargo test -p fs-starter-host -- --ignored`.

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org). The application is still pending: Windows packages are to be signed through the SignPath Foundation once it is approved; until then the current packages are unsigned.

- Releases are built only by GitHub Actions from a tagged commit, never on a developer machine.
- Committers and reviewers: members of the GitHub organization [FreeSynergy-Net](https://github.com/FreeSynergy-Net).
- Approvers: the project owner, GitHub account [LordKalEl](https://github.com/LordKalEl).
- Contact: support@freesynergy.net
- Privacy: see [PRIVACY.md](PRIVACY.md).

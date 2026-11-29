# Privacy statement (fs-starter)

fs-starter is a local program. It does not transfer any information to other networked systems unless a user explicitly requests it.

- Data stays on the user's own computer. Program data and settings are local files; the program talks to its module services over local connections on the same machine.
- The source code contains no telemetry and no analytics.
- The update hook (see `crates/fs-starter-host/src/update/`) watches the program's own file and module services on the local machine. The source of updates (`fs-update`) is not connected yet, so no update check reaches the network. If it is connected later, this statement will be changed before the release.

Questions: support@freesynergy.net

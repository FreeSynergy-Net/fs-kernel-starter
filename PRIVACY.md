# Privacy statement (fs-starter)

fs-starter is a local program. It does not transfer any information to other networked systems unless a user explicitly requests it.

- Data stays on the user's own computer. Program data, settings and the single-instance socket are local files and local sockets (on Linux under `$XDG_RUNTIME_DIR`, on Windows a named pipe for the current user).
- The source code contains no telemetry and no analytics.
- The update hook (see `crates/fs-starter-host/src/update/`) watches the program's own file and module services on the local machine. The source of updates (`fs-update`) is not connected yet, so no update check reaches the network. If it is connected later, this statement will be changed before the release.

Questions: support@freesynergy.net

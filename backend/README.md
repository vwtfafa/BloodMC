# Blood backend

The backend is a Blood package pinned to compiler 0.0.25. It uses the official Blood `jsonrpc` package and newline-delimited JSON-RPC over stdin/stdout.

## Build and test

From this directory:

~~~powershell
blood --version
blood check
blood test
blood build bloodmc_backend.main -o ..\target\bloodmc-backend.exe
~~~

The backend reserves stdout for JSON-RPC responses. Diagnostics belong on stderr.

## Implemented methods

- `system.health` — backend status and version.
- `system.events.poll` — return and clear queued backend lifecycle events.
- `server.list` — list persisted server profiles.
- `server.register` — validate required profile fields and register a profile; duplicate directories are rejected.
- `server.get` — retrieve a profile by ID.

## Persistence

The registry is stored as JSON in `servers.json` under the data directory.

- Set `BLOODMC_DATA_DIR` to choose a data directory.
- If unset, the backend uses `.bloodmc` relative to its working directory.
- The registry stores profile IDs, names, directories, and the next ID.
- The backend does not yet inspect the selected directory or create, start, stop, or update Minecraft server files. Those operations are planned for later milestones.

## Event model

Events are queued in the backend and retrieved by polling `system.events.poll`. Current events include `system.ready`, `system.error`, and `server.registered`. This is polling over JSON-RPC, not an unsolicited streaming channel.
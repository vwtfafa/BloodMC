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
- `server.list` — list in-memory server profiles.
- `server.register` — register a profile in memory (does not inspect or modify its directory).
- `server.get` — retrieve a profile by ID.

The initial registry is intentionally in-memory. Persistence and actual Paper process management are out of scope for BMC-001.

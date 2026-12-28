# IPC

## Transport

JSON-RPC 2.0 messages are newline-delimited. Each request and response occupies one UTF-8 line. Backend stdout must not contain non-protocol output; diagnostics belong on stderr.

The Rust desktop sends one request and reads one response at a time. The Blood backend accepts multiple requests until stdin closes.

## Implemented methods

- `system.health` — returns backend status and version.
- `server.list` — returns the registered server profile array loaded from the persistent registry.
- `server.register` — accepts `{ "name": "...", "directory": "..." }`, validates non-empty fields and rejects duplicate directories, persists the updated registry, then returns the new profile.
- `server.get` — accepts `{ "id": 1 }` and returns a profile or JSON null.

Registration is metadata-only in BMC-001. The backend persists profiles as JSON using Blood's filesystem capability. Set `BLOODMC_DATA_DIR` to choose the data directory; the default is `.bloodmc` relative to the backend working directory. The backend does not verify that a directory exists, start a process, or modify server files.

## Events

BMC-001 uses explicit event polling over JSON-RPC rather than an unsolicited stdout side-channel. The desktop polls after startup and profile operations; event payloads are validated against `protocol/events-schema.json`.

## Error handling

The backend uses JSON-RPC 2.0 error responses for malformed requests, invalid parameters, and unknown methods. The desktop reports backend process exit, broken pipes, invalid JSON, and RPC errors.

Machine-readable request and event envelopes are in `protocol/rpc-schema.json` and `protocol/events-schema.json`.

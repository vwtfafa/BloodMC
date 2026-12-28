# IPC

## Transport

JSON-RPC 2.0 messages are newline-delimited. Each request or response occupies one UTF-8 line. Backend stdout must not contain non-protocol output; diagnostics belong on stderr.

## Initial methods

- `system.health` — report backend readiness and protocol version.
- `server.list` — list registered server profiles.
- `server.register` — register a server directory/profile.
- `server.get` — retrieve one registered profile.

## Initial events

- `system.ready`
- `system.error`
- `server.registered`

## Error handling

Malformed JSON must not crash the backend. Invalid requests receive a JSON-RPC error response where a response can be safely correlated. The desktop must handle backend exit, broken pipes, and incomplete lines.

The machine-readable request envelope is in `protocol/rpc-schema.json`. This schema is an initial contract, not a complete JSON-RPC implementation specification.

# Architecture

## Process model

The GPUI desktop application launches the Blood backend as a child process. The two processes communicate through newline-delimited JSON-RPC on stdin/stdout.

- stdout is reserved exclusively for protocol messages.
- stderr carries diagnostics and logs.
- The desktop monitors process exit and reports disconnects.
- Requests and events are versioned and documented under `protocol/`.

## Responsibilities

### Desktop (Rust + GPUI)

- Window, navigation, views, and presentation state.
- Start/stop the backend process.
- Encode requests and decode responses/events.
- Surface backend errors and process termination.

### Backend (Blood)

- Application core and server registry.
- Paper server lifecycle and log streaming.
- Modrinth API client.
- MCP stdio and localhost HTTP transports.
- Backup operations and persistence.

## Implementation rule

Blood and GPUI are both subject to active API/toolchain validation. Do not invent syntax, APIs, crate versions, or compiler commands. Record verified versions and commands in the implementation report before depending on them.

## Security boundaries

- No arbitrary command execution exposed to MCP.
- Validate all filesystem paths before operating on server directories.
- Keep HTTP MCP bound to loopback by default.
- Require explicit confirmation for stop/restart/update/backup actions as appropriate.

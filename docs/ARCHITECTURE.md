# Architecture

## Process model

The GPUI desktop application launches the Blood backend as a child process. The two processes communicate through JSON-RPC 2.0 messages framed as newline-delimited JSON on stdin/stdout.

- stdout is reserved exclusively for protocol messages.
- stderr carries backend diagnostics.
- The desktop owns the child process and terminates it when the application closes.
- The backend currently keeps server profiles in memory; no server files are touched in BMC-001.

## Responsibilities

### Desktop (Rust + GPUI)

- Window, navigation, views, and presentation state.
- Start the backend executable, or use `blood run` as a development fallback.
- Encode JSON-RPC requests and decode responses.
- Display connection errors and server registry counts.

### Backend (Blood)

- JSON-RPC request dispatch using the official `jsonrpc` package.
- Health endpoint and in-memory server profile registry.
- Newline-delimited stdio framing.

## Verified toolchain decisions

- GPUI crates are pinned together at 0.3.0. The official quick start uses `gpui_platform::application()`, `Application::run`, `open_window`, and a `Render` root view.
- Blood package pins compiler 0.0.25 and uses the official `jsonrpc` package.
- The GitHub workflow builds the Blood backend on Linux and checks the GPUI desktop on Windows. Windows Blood runtime/build remains experimental and is not claimed as verified by this CI.

## Security boundaries

- No arbitrary command execution is exposed over RPC or MCP.
- BMC-001 only stores profile metadata in memory.
- Future filesystem operations must constrain paths to explicitly registered server roots.
- HTTP MCP must remain loopback-only by default and require authentication before remote exposure.

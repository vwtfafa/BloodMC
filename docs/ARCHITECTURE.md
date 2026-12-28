# Architecture

## Process model

The GPUI desktop application launches the Blood backend as a child process. The two processes communicate through JSON-RPC 2.0 messages framed as newline-delimited JSON on stdin/stdout.

- stdout is reserved exclusively for protocol messages.
- stderr carries backend diagnostics.
- The desktop owns the child process and terminates it when the application closes.
- The backend persists the server-profile registry as JSON through Blood's filesystem capability. `BLOODMC_DATA_DIR` overrides the data directory; the default is `.bloodmc` relative to the backend working directory.
- Lifecycle events are queued by the Blood core and consumed through `system.events.poll`.
- The current BMC-001 registry stores profile identity, display name, and directory. It does not yet inspect or manage Minecraft server files.

## Responsibilities

### Desktop (Rust + GPUI)

- Window, navigation, views, and presentation state.
- Start the backend executable, or use `blood run` as a development fallback.
- Encode JSON-RPC requests and decode responses.
- Display connection state, registered profiles, and backend events.
- Keep filesystem scans, network requests, downloads, and server process operations off the UI thread as those features are introduced.

### Backend (Blood)

- JSON-RPC request dispatch using the official `jsonrpc` package.
- Health endpoint, persistent server-profile registry, and pollable lifecycle events.
- Newline-delimited stdio framing.
- Future server filesystem and process operations, constrained to explicitly registered or user-selected server directories.

## Server metadata and caching plan

- Imported servers will be scanned incrementally rather than rescanned on every UI render.
- Cache entries will include a normalized metadata record and fingerprints for the files used to derive it (for example file size and modification time).
- An unchanged fingerprint permits reuse of cached metadata; a changed or missing fingerprint invalidates only the affected server's metadata.
- Explicit refresh and pre-operation validation will bypass stale cache entries.
- API responses such as Paper version/build metadata will use a bounded TTL cache. The cache is for responsive browsing only; create/update actions must revalidate the selected build and its download metadata.
- All long-running work will be cancellable, bounded, and reported through progress/events.

## Paper integration

- Use PaperMC's current Fill Downloads REST API v3, not the retired v2 endpoints.
- Send a descriptive, non-generic User-Agent with a project/contact URL.
- Resolve versions and builds from API responses; use the provided download URL and SHA-256 checksum rather than constructing download URLs.
- Prefer stable builds by default and make non-stable channels an explicit choice.
- Download to a temporary file, verify its checksum, then atomically move it into place.
- Create `eula.txt` with `eula=false`; only write `eula=true` after a clear, explicit user confirmation in the UI.

## Verified toolchain decisions

- GPUI crates are pinned together at 0.3.0. The official quick start uses `gpui_platform::application()`, `Application::run`, `open_window`, and a `Render` root view.
- Blood package pins compiler 0.0.25 and uses the official `jsonrpc` package plus `std.sys.Fs` for the registry.
- The GitHub workflow builds the Blood backend on Linux and checks the GPUI desktop on Windows. Windows Blood runtime/build remains experimental and is not claimed as verified by this CI.

## Security and data-integrity boundaries

- No arbitrary command execution is exposed over RPC or MCP.
- Server operations must be limited to paths explicitly selected or registered by the user; reject path traversal and unsafe symlink escapes.
- Never silently accept the Minecraft EULA, overwrite a server JAR, or stop a process BloodMC did not launch.
- Never replace a JAR before a completed download and successful checksum verification.
- HTTP MCP must remain loopback-only by default and require authentication before remote exposure.
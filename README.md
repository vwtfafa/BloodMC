# BloodMC

A local-first Minecraft Paper server manager built with **Blood**, **GPUI**, and **MCP**.

> **Status:** BMC-001 bootstrap plus server import/creation, Paper build updates, Modrinth content management for plugins and datapacks, and a GitHub-release self-updater are implemented. Server lifecycle/console, backups, and MCP remain planned. CI results are the source of truth for build status.

## Goals

- Manage local Paper servers: register, start, stop, inspect status, and view live logs.
- Discover and manage plugins through the Modrinth API.
- Expose a safe, fixed set of MCP tools for AI clients.
- Keep server files and management local-first.

## Architecture

~~~text
GPUI Desktop (Rust)
        |
        | JSON-RPC 2.0 over newline-delimited stdin/stdout
        v
Blood Core
  ├── Paper server lifecycle (BMC-002)
  ├── Modrinth client (BMC-003)
  ├── MCP (STDIO + localhost HTTP; BMC-004/005)
  └── persistence / backups (BMC-006)
~~~

The desktop process launches the Blood backend as a child process. stdout is reserved for protocol messages; backend diagnostics go to stderr.

## Technology boundaries

- **Blood:** application core, server management, Modrinth integration, MCP transports.
- **Rust + GPUI:** desktop UI and the minimal process/IPC host needed to launch Blood.
- **No Node.js, Python, or Java backend.**
- The server registry is persisted atomically by the Blood backend only when it changes. Set `BLOODMC_DATA_DIR` to choose its data directory; the default is `.bloodmc` next to the backend executable (or next to `BloodMC.exe` when started through `blood run`).

## Implemented features

- GPUI desktop shell with Home, Servers, Content, Console, Backups, and Settings navigation. Long pages scroll vertically.
- Blood backend using the official Blood JSON-RPC package. Implemented RPC methods: `system.health`, `server.list`, `server.register`, `server.get`, and `system.events.poll`.
- Backend communication runs on a dedicated worker thread, so blocking stdin/stdout RPC never blocks the UI thread. Startup connects asynchronously.
- Server profiles persist between backend launches. Duplicate directories are rejected case-insensitively and with normalized separators/trailing slashes.
- Servers view: create a new Paper server in an empty directory from the official Paper API (verified SHA-256 download, rollback cleanup, `eula.txt` with `eula=false`), or scan and import an existing server directory.
- Existing-server metadata scan detects Paper/Purpur/Spigot/CraftBukkit/Vanilla, Minecraft version, Paper build, plugins, `eula.txt`, `server.properties`, and worlds (`level-name` plus folders containing `level.dat`). Results are cached behind file-size/modification fingerprints.
- Explicit EULA acceptance writes `eula=true` only after the user confirms.
- Paper updates download the latest stable build with a fresh API lookup, verify size/SHA-256, keep a `.bloodmc-backup` copy, and restore it on failure.
- Content page: search Modrinth for plugins and datapacks, install compatible versions (stable releases preferred) and update managed entries with SHA-512 verification, backups, and batch rollback. Plugins and datapacks use separate registry records per world.
- Settings page: self-updater checks GitHub Releases, validates the update manifest and SHA-256, and swaps the executable through a PowerShell helper while keeping a backup.

## Development

### Desktop (Windows)

Install stable Rust and the Visual Studio C++ Build Tools / Windows SDK required by GPUI.

~~~powershell
cargo check --workspace
cargo run -p bloodmc-desktop
~~~

The desktop looks for a compiled backend next to the desktop executable (`bloodmc-backend.exe` or `backend/bloodmc-backend.exe`) and in `target/`/`target/release/`. Source checkouts fall back to `blood run` in the backend package directory. Set `BLOODMC_BACKEND` to override the executable path. The release executable does not bundle the backend yet, so provide it or point `BLOODMC_BACKEND` at a build.

### Blood backend

Install the Blood 0.0.25 toolchain, then from `backend/`:

~~~powershell
blood --version
blood check
blood test
blood build bloodmc_backend.main -o ..\target\bloodmc-backend.exe
~~~

Blood's Windows target is still experimental. The CI currently checks the Blood backend on Linux and compiles the GPUI desktop on Windows.

## Safety and reliability

- MCP will expose fixed, documented tools; no arbitrary shell-command execution.
- Destructive operations require explicit confirmation.
- Plugin updates must verify project/version compatibility and create a backup before replacing files.
- HTTP MCP defaults to `127.0.0.1`; remote exposure requires deliberate authentication and security configuration.
- Creating a Paper server, importing metadata, updating Paper, and installing content only touch the server directory the user selected and confirmed as stopped. Console/process control and backups are not implemented yet.

## Roadmap

| ID | Milestone | Scope |
|---|---|---|
| BMC-001 | Desktop Bootstrap | GPUI shell, Blood process, JSON-RPC IPC |
| BMC-002 | Minecraft Core | Paper server lifecycle, status, live console |
| BMC-003 | Modrinth | Plugin detection, compatible versions, updates |
| BMC-004 | MCP STDIO | Fixed MCP tools over stdio |
| BMC-005 | MCP HTTP | Authenticated localhost Streamable HTTP |
| BMC-006 | Backups | Backup creation, listing, restore workflow |

See [Architecture](docs/ARCHITECTURE.md), [IPC protocol](docs/IPC.md), [MCP tool policy](docs/MCP_TOOLS.md), and [Roadmap](docs/ROADMAP.md).

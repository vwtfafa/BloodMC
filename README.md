# BloodMC

A local-first Minecraft Paper server manager built with **Blood**, **GPUI**, and **MCP**.

> **Status:** BMC-001 implementation in progress. The desktop now has a server-profile registration view, and the Blood backend persists the registry. CI results are the source of truth for build status.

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
- The BMC-001 server registry is persisted by the Blood backend. Set `BLOODMC_DATA_DIR` to choose its data directory; the default is `.bloodmc` relative to the backend working directory.

## BMC-001 implementation

- GPUI desktop shell with Dashboard, Servers, Plugins, Console, Backups, and Settings navigation.
- Blood backend using the official Blood JSON-RPC package.
- Implemented RPC methods: `system.health`, `server.list`, `server.register`, and `server.get`.
- The Servers view registers and lists profiles through JSON-RPC. Profiles persist between backend launches.
- The desktop consumes `system.ready`, `system.error`, and `server.registered` events through `system.events.poll`.
- Registration is metadata-only. BMC-001 does not inspect, start, or modify a Minecraft server.
- Rust desktop launches the backend and performs health/list requests over newline-delimited JSON-RPC.

## Development

### Desktop (Windows)

Install stable Rust and the Visual Studio C++ Build Tools / Windows SDK required by GPUI.

~~~powershell
cargo check --workspace
cargo run -p bloodmc-desktop
~~~

If a compiled backend exists at `target/bloodmc-backend.exe`, the desktop launches it. Otherwise it tries `blood run` from the backend package directory. Set `BLOODMC_BACKEND` to override the executable path.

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
- BMC-001 does not modify real Minecraft servers.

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

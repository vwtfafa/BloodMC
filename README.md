# BloodMC

A local-first Minecraft Paper server manager built with **Blood**, **GPUI**, and **MCP**.

> **Status:** Early planning / bootstrap. The first milestone is BMC-001 (Desktop Bootstrap). APIs and compiler support are being validated before implementation; no unverified Blood or GPUI APIs are assumed.

## Goals

- Manage local Paper servers: register, start, stop, inspect status, and view live logs.
- Discover and manage plugins through the Modrinth API.
- Expose a safe, fixed set of MCP tools for AI clients.
- Keep server files and management local-first.

## Planned architecture

```text
GPUI Desktop (Rust)
        |
        | JSON-RPC over newline-delimited JSON
        v
Blood Core
  ├── Paper server lifecycle
  ├── Modrinth client
  ├── MCP (STDIO + localhost HTTP)
  └── persistence / backups
```

The desktop process launches the Blood backend and communicates over stdin/stdout. Backend diagnostics go to stderr so they cannot corrupt the IPC stream.

## Technology boundaries

- **Blood:** application core, server management, Modrinth integration, MCP transports.
- **Rust + GPUI:** desktop UI and the minimal process/IPC host needed to launch Blood.
- **No Node.js, Python, or Java backend.**
- SQLite will only be used if supported by verified Blood APIs; otherwise a supported storage option will be selected.

## Safety and reliability

- MCP exposes fixed, documented tools; no arbitrary shell-command execution.
- Destructive operations require explicit confirmation.
- Plugin updates should verify project/version compatibility and create a backup before replacing files.
- HTTP MCP defaults to `127.0.0.1`; remote exposure requires deliberate authentication and security configuration.
- Initial development must not modify real Minecraft servers.

## Roadmap

| ID | Milestone | Scope |
|---|---|---|
| BMC-001 | Desktop Bootstrap | Validate toolchains, create GPUI shell, Blood process, JSON-RPC IPC |
| BMC-002 | Minecraft Core | Paper server registration, lifecycle, status, live console |
| BMC-003 | Modrinth | Plugin detection, project mapping, compatible versions, updates |
| BMC-004 | MCP STDIO | Fixed MCP tools over stdio |
| BMC-005 | MCP HTTP | Authenticated localhost Streamable HTTP transport |
| BMC-006 | Backups | Backup creation, listing, restore workflow |

## Development

See:
- [Architecture](docs/ARCHITECTURE.md)
- [IPC protocol](docs/IPC.md)
- [MCP tool policy](docs/MCP_TOOLS.md)
- [BMC-001 plan](docs/ROADMAP.md)

The CI workflow currently performs repository and protocol checks. Build/test jobs will be added after the Blood compiler and compatible GPUI dependency/API are verified on Windows.

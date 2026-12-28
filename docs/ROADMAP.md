# Roadmap

## BMC-001 — Desktop Bootstrap

- [x] Pin GPUI crates together at 0.3.0 and use the official standalone application pattern.
- [x] Pin Blood compiler 0.0.25 and declare the official JSON-RPC package dependency.
- [x] Create the GPUI desktop shell and working navigation.
- [x] Implement the Blood backend health endpoint and in-memory server registry.
- [x] Implement newline-delimited JSON-RPC over stdin/stdout.
- [x] Integrate desktop process startup, health checks, and server-list refresh.
- [ ] Pass the first GitHub Actions Blood and Windows GPUI build/test runs.
- [ ] Verify a local end-to-end run on Windows 11 with the Blood backend executable.

**Out of scope:** Modrinth, MCP, real server lifecycle operations, persistence, and modifications to existing Minecraft servers.

## BMC-002 — Minecraft Core

- [ ] Register Paper server profiles with filesystem validation.
- [ ] Start and stop servers through the backend.
- [ ] Stream console output and report process status.
- [ ] Validate process ownership and graceful shutdown.

## BMC-003 — Modrinth

- [ ] Search and resolve plugin projects.
- [ ] Detect installed plugin metadata and hashes.
- [ ] Filter compatible Paper/Minecraft versions.
- [ ] Preview updates and dependencies.
- [ ] Back up before approved replacement.

## BMC-004 / BMC-005 — MCP

- [ ] Implement fixed MCP tools over stdio.
- [ ] Add authenticated localhost Streamable HTTP.
- [ ] Test malformed requests, permissions, and confirmation gates.

## BMC-006 — Backups

- [ ] Create and list backups.
- [ ] Verify backup integrity.
- [ ] Design a safe, explicit restore flow.

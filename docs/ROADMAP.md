# Roadmap

## BMC-001 — Desktop Bootstrap

- [ ] Verify the Blood compiler, language syntax, and supported filesystem/process/JSON APIs.
- [ ] Verify current GPUI APIs and Windows 11 support; pin compatible dependencies.
- [ ] Create the GPUI desktop shell and working navigation.
- [ ] Implement the Blood backend startup and health endpoint.
- [ ] Implement newline-delimited JSON-RPC over stdin/stdout.
- [ ] Integrate process startup, health checks, errors, and disconnect handling.
- [ ] Add protocol and integration tests.
- [ ] Document exact verified toolchain versions and build/test commands.

**Out of scope:** Modrinth, MCP, real server lifecycle operations, and modifications to existing Minecraft servers.

## BMC-002 — Minecraft Core

- [ ] Register Paper server profiles.
- [ ] Start and stop servers through the backend.
- [ ] Stream console output and report process status.
- [ ] Validate paths and process ownership.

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

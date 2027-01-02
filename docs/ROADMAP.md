# Roadmap

BloodMC is a local-first Paper server manager. Since **0.2** the whole application is written in **Blood** (toolchain **0.0.30**): the window and a single background worker live in one process and communicate over in-process channels. There is **no separate backend process and no legacy backend JSON-RPC anymore** — the 0.1 Rust/GPUI desktop + Blood JSON-RPC backend were removed in the 0.2 rewrite (the only JSON-RPC left is the fixed stdio MCP transport). See [ARCHITECTURE.md](ARCHITECTURE.md).

## Current status — 0.2 Blood rewrite (2027-01-02, HEAD `4a461e4`)

### Already working (code + CI + local E2E check)

- Seven-page Blood UI (Home, Servers, Content, Console, Backups, Players, Settings) with a shared theme token/card system.
- Local server registry in `servers.json` with atomic writes; loaded before the first window frame; writable-folder probe, per-user data folder fallback and legacy notice.
- Paper version/build loading from the Fill v3 API; server creation with SHA-256 + size verification, temp-file + atomic move, `eula=false`, and explicit EULA acceptance.
- Existing-server import and metadata scan: JAR name, JAR manifest/Paperclip classes, `version_history.json`, the `logs/latest.log` Paper banner, the `server.jar.version` marker (`<mc>:<build>`), `server.properties` `level-name`, plugin count, worlds and EULA state; fingerprinted `meta-cache.json` avoids rescanning unchanged servers and is invalidated by mutations/restores.
- Paper update to the newest stable build for the same MC version, with JAR backup, rollback and a `.bloodmc-paper-build` marker.
- Modrinth discovery with `project_type` facets; plugin/datapack install with SHA-512 verification, streaming file hashes, file-backed download plans, staging, backup, commit/rollback and required first-level dependencies; downgrade-safe update checks (per-entry errors, compatibility fallback) and batched updates; a managed-content registry and `level-name`-based world picker.
- Dependency previews, optional dependency selection, live content download progress/cancellation, and the 0.0.30 ZIP backup path fix are implemented.
- Server lifecycle and console: start/stop with configurable timeout, restart flow, incremental log tail (BloodMC console log or Paper `logs/latest.log`), command history, local echo, filter, pause/follow tail, copy, quick commands, startup diagnosis, port preflight, exit history/reap, and live RAM/uptime + Server List Ping status.
- Backups: create/list/verify/delete/restore with slim/full profiles, rotation, pre-restore safety copies, size warning, and a stopped-server + confirmation gate before restoring.
- Settings page with Java runtime detection/compatibility, memory/JVM flags (Aikar + validated extra args), stop timeout and backup retention in `settings.json`.
- Inline validated `server.properties` editor with atomic save and backup.
- Command palette (`Ctrl/Cmd+K`) with ranked search over page navigation, server start/stop/restart, backup, content-update, Java detection and app-update commands, plus `Ctrl/Cmd+1..6` page shortcuts.
- Server list with name/folder search and a per-server detail view (Overview, `server.properties`, Players tabs) with quick actions that open Console, Backups, Content or Players already pointed at that server.
- MCP stdio server (`BloodMC.exe mcp`) with a fixed safe tool set and documented aliases.
- Confirmed MCP runtime actions (`server.start`, `server.stop`, `backup.create`) share the runtime lock and require explicit confirmation.
- Paper and app downloads report byte progress and can be cancelled.
- Self-update from GitHub releases with manifest SHA-256/size validation and a PowerShell swap/restart helper.
- CI: `blood pkg fetch`, `blood check`, native `blood test` on Linux (clang), advisory `blood lint`, native `blood test` + `BloodMC.exe` build/artifact on Windows, and release publishing on `main`.

### Fixed on `fix/startup-poll-blood-028` (PR #12)

- **App stuck on “Connecting…” / Backend offline:** the old startup set `polling=true` but never scheduled the first `Msg.Poll`, so worker results were never collected. The registry is now loaded synchronously before `ui.app.run`; the poll chain starts with the first real job. Verified with a screenshot of the CI-built exe showing **Connected · ready** and the registered server.
- Blood toolchain, `package.lock`, CI action and Windows archive pinned/verified to **0.0.30**.
- **Re-scan registered servers** from their profile card (`Scan & detect metadata`); EULA and Paper-update actions are reachable after a restart without the “directory already registered” import workaround (old audit K-1). The metadata panel renders inside the matching server card and is covered by the navigation/render test.
- Modrinth search sends `project_type:plugin|datapack` facets (M-4).
- Content async results carry their server directory; late answers for a switched-away server are discarded, and switching servers during a content job is blocked (M-1).
- A malformed managed-content record is skipped instead of failing the whole inventory (M-14).
- Registration result is shown in the form message (N-1); the datapack world field only shows on the Datapack tab (N-5); the stopped-confirmation resets on a new scan (N-3); the dead `LoadState/Loaded` path was removed (N-7).

### Remaining work (updated 2027-01-02)

Done since the 0.2 rewrite: lifecycle/console (BMC-004), backups/restore with profiles and rotation
(BMC-007, IMP-18), stdio MCP (BMC-008, IMP-32), W1 hardening (IMP-01..08), cooperative cancel/shutdown
(IMP-09), Java detection/JVM settings (IMP-10), startup diagnostics/port preflight (IMP-11), console UX
(IMP-12), profile rename/duplicate/remove (IMP-13), streaming file hashes and file-based download plans
(IMP-14 core), content update hardening (IMP-15), world picker (IMP-16), required first-level dependencies
(IMP-17 core, including pre-install dependency preview and confirmation), `server.properties` editor (IMP-20), metadata cache (IMP-24), log viewer (IMP-27),
monitoring RAM/uptime + SLP (IMP-28 A+B), backup schedules with per-server settings and retention (IMP-19),
player/ops/whitelist/ban access lists (IMP-21), Home dashboard with attention items (IMP-23), server
configuration/network hints on scanned servers (IMP-29), a redacted diagnostics/support bundle (IMP-30),
first-run onboarding with `start.bat`/`start.sh` import suggestions and automatic Paper version/build loading
(IMP-22), command palette with keyboard shortcuts (IMP-26), server list search and detail view (IMP-25), CI
Windows native tests (IMP-35), UI refresh/theme tokens (IMP-37 core), and the Windows updater path fix.

Open items, roughly in priority order (see [IMPROVEMENT_PLAN.md](IMPROVEMENT_PLAN.md) for details):

1. **Transitive dependency hardening (IMP-17 rest):** optional dependencies are selectable and join the capped dependency graph; verify missing/installed edges and large graphs against real projects.
2. **MCP HTTP transport (IMP-34):** stdio action tools and the shared runtime lock are implemented; add loopback Streamable HTTP with Bearer token and Origin validation.
3. **UX/IA:** a11y/focus/narrow-window pass (IMP-37 rest).
4. **Security/infra:** update signature + anti-rollback + TEMP staging (IMP-31), streaming ZIP backups, bounded JAR metadata reads, Modrinth icon cache (IMP-38), i18n preparation (IMP-39).
5. **Tests/maintenance:** filled-state render tests per page (IMP-36 rest), split the large hot files (`view.blood`, `update.blood`, `content.blood`).

The engineering requirements at the bottom of this document (responsive UI, bounded concurrency/cancellation, cache freshness, path containment, no silent EULA/JAR/process actions, stdout reserved for protocol data) still apply.
---

## Archive — original 0.1 plan (Rust + GPUI desktop, Blood JSON-RPC backend)

> The checkboxes below describe the removed 0.1 architecture. They are kept for history; use the **Current status** section above for the real 0.2 state.

## BMC-001 — Desktop Bootstrap

- [x] Pin GPUI crates together at 0.3.0 and use the official standalone application pattern.
- [x] Pin Blood compiler 0.0.25 and declare the official JSON-RPC package dependency.
- [x] Create the GPUI desktop shell and working navigation.
- [x] Implement the Blood backend health endpoint and server registry.
- [x] Implement newline-delimited JSON-RPC over stdin/stdout.
- [x] Integrate desktop process startup, health checks, and server-list refresh.
- [x] Persist server profile metadata as JSON and load it on startup.
- [x] Add pollable backend lifecycle events and display them in the desktop UI.
- [x] Add Rust dependency/build caching to the Windows CI job.
- [x] Pass the complete GitHub Actions run, including Windows desktop tests (run #72).
- [ ] Verify a local end-to-end run on Windows 11 with the Blood backend executable.
- [ ] Replace the temporary keyboard-driven fields with proper GPUI text inputs.

**Status:** Core implementation is present; final CI and local UI verification remain.

## BMC-002 — Existing Server Import & Metadata

- [ ] Add an existing Minecraft/Paper server by selecting its directory.
- [ ] Validate the selected directory without modifying it.
- [ ] Detect server type, Minecraft version, Paper build, Java requirements, and common server files where available.
- [ ] Detect eula.txt, server.properties, plugins/, and the server JAR.
- [ ] Store normalized metadata and scan timestamps in the local registry.
- [ ] Cache metadata using file identity/size/modified-time fingerprints; avoid rescanning unchanged files.
- [ ] Refresh metadata on demand and invalidate only affected cache entries.
- [ ] Keep directory scanning off the UI thread and report progress/errors.

## BMC-003 — Create a Paper Server

- [ ] Load available Paper Minecraft versions from the official Paper downloads API.
- [ ] Load available builds for the selected version and show build/channel information.
- [ ] Create a server in a user-selected empty directory.
- [ ] Download the selected Paper build with progress, cancellation, and integrity verification.
- [ ] Install the JAR safely using a temporary file and atomic move.
- [ ] Generate initial server configuration only when requested.
- [ ] Create eula.txt with eula=false by default.
- [ ] Provide an explicit EULA confirmation in the UI; only write eula=true after the user confirms.
- [ ] Save the created server profile and detected metadata.

## BMC-004 — Server Lifecycle & Console

- [ ] Start and stop registered servers through the backend.
- [ ] Check Java availability and the selected server's Java compatibility.
- [ ] Configure memory and JVM arguments with safe validation.
- [ ] Stream console output and accept console commands.
- [ ] Report process status, exit codes, and startup failures.
- [ ] Support graceful shutdown before a configurable forced-stop timeout.
- [ ] Ensure only processes launched by BloodMC can be stopped by BloodMC.

## BMC-005 — Paper Build Updates

- [ ] Check the official Paper API for newer builds of each registered Paper server.
- [ ] Show installed and available build metadata in the UI.
- [ ] Let the user review and approve an update.
- [ ] Back up the current JAR before replacement.
- [ ] Download to a temporary file and verify its checksum when provided.
- [ ] Replace the JAR atomically and retain a rollback path.
- [ ] Never update a running server; explain how to stop it first.

## BMC-006 — Plugin Management (Modrinth)

- [ ] Search and resolve plugin projects.
- [ ] Detect installed plugin metadata and hashes.
- [ ] Filter compatible Paper/Minecraft versions.
- [ ] Preview updates and dependencies.
- [ ] Back up before approved replacement.

## BMC-007 — Backups

- [ ] Create and list backups.
- [ ] Verify backup integrity.
- [ ] Design a safe, explicit restore flow.

## BMC-008 — MCP

- [ ] Implement fixed MCP tools over stdio.
- [ ] Add authenticated localhost Streamable HTTP.
- [ ] Test malformed requests, permissions, and confirmation gates.

## Engineering requirements

- Keep the GPUI interface responsive: network requests, downloads, filesystem scans, and process operations must run outside the UI thread.
- Use bounded concurrency, cancellation, progress events, and timeouts for long-running work.
- Cache metadata and API responses with explicit freshness/expiry rules; never treat stale cache as authoritative when an update/install action is about to run.
- Validate paths and keep all file writes inside the server directory explicitly selected by the user.
- Never silently accept the Minecraft EULA, overwrite a server JAR, or stop an unrelated process.
- Keep stdout reserved for JSON-RPC; backend diagnostics go to stderr.
- No arbitrary command execution is exposed over RPC or MCP.
# Roadmap

BloodMC is a local-first Paper server manager. Since **0.2** the whole application is written in **Blood** (toolchain **0.0.28**): the window and a single background worker live in one process and communicate over in-process channels. There is **no separate backend process and no JSON-RPC anymore** — the 0.1 Rust/GPUI desktop + Blood JSON-RPC backend were removed in the 0.2 rewrite. See [ARCHITECTURE.md](ARCHITECTURE.md).

## Current status — 0.2 Blood rewrite (2026-12-30)

### Already working (code + CI + local E2E check)

- Six-page Blood UI (Home, Servers, Content, Console, Backups, Settings); Console and Backups are honest placeholders.
- Local server registry in `servers.json` with atomic writes; loaded before the first window frame.
- Paper version/build loading from the Fill v3 API; server creation with SHA-256 + size verification, temp-file + atomic move, `eula=false`, and explicit EULA acceptance.
- Existing-server import and metadata scan: JAR name, JAR manifest/Paperclip classes, `version_history.json`, the `logs/latest.log` Paper banner, the `server.jar.version` marker (`<mc>:<build>`), `server.properties` `level-name`, plugin count, worlds and EULA state.
- Paper update to the newest stable build for the same MC version, with JAR backup, rollback and a `.bloodmc-paper-build` marker.
- Modrinth discovery with `project_type` facets; plugin/datapack install with SHA-512 verification, staging, backup, commit/rollback; update checks and batched updates; a managed-content registry.
- Self-update from GitHub releases with manifest SHA-256/size validation and a PowerShell swap/restart helper.
- CI: `blood check`, native `blood test` on Linux (clang), and a Windows `BloodMC.exe` build.

### Fixed on `fix/startup-poll-blood-028` (PR #12)

- **App stuck on “Connecting…” / Backend offline:** the old startup set `polling=true` but never scheduled the first `Msg.Poll`, so worker results were never collected. The registry is now loaded synchronously before `ui.app.run`; the poll chain starts with the first real job. Verified with a screenshot of the CI-built exe showing **Connected · ready** and the registered server.
- Blood toolchain, `package.lock`, CI action and Windows archive pinned/verified to **0.0.28**.
- **Re-scan registered servers** from their profile card (`Scan & detect metadata`); EULA and Paper-update actions are reachable after a restart without the “directory already registered” import workaround (old audit K-1). The metadata panel renders inside the matching server card and is covered by the navigation/render test.
- Modrinth search sends `project_type:plugin|datapack` facets (M-4).
- Content async results carry their server directory; late answers for a switched-away server are discarded, and switching servers during a content job is blocked (M-1).
- A malformed managed-content record is skipped instead of failing the whole inventory (M-14).
- Registration result is shown in the form message (N-1); the datapack world field only shows on the Datapack tab (N-5); the stopped-confirmation resets on a new scan (N-3); the dead `LoadState/Loaded` path was removed (N-7).

### Remaining work, in priority order

1. **BMC-004 — Server lifecycle & console (biggest missing feature):** start/stop the Java process through the worker, Java availability/compatibility check, validated memory/JVM arguments, streamed console output and command input, exit-code/startup-failure reporting, graceful stop with forced-stop timeout, and only manage processes BloodMC itself launched.
2. **BMC-007 — Backups:** create/list/verify backups and an explicit, reviewed restore flow (today only per-file JAR/content backups exist).
3. **BMC-008 — MCP:** fixed tools over stdio, authenticated localhost Streamable HTTP, malformed-request/permission/confirmation-gate tests. [MCP_TOOLS.md](MCP_TOOLS.md) is still the 0.1 plan.
4. **Runtime robustness (audit M-3/M-9/M-10/M-11/M-12/M-15/M-16, N-4):**
   - Window close / “Update & restart” currently joins the worker and can wait on a long download or an open folder dialog; add cancellation/timeouts and don’t leave a headless process. The framework-idiomatic alternative to the self-perpetuating `Cmds.after` chain is a full `ui.app.Runner` with a conditional `Shell.every("worker-poll", 60ms, Msg.Poll)`.
   - Probe the data directory for writability and fall back to `%LOCALAPPDATA%\BloodMC`; don’t mask a failed `current_exe()` PowerShell lookup with a CWD-relative `.bloodmc`; add timeouts to helper PowerShell calls.
   - Write `eula.txt` and the build marker atomically; surface rollback/restore errors and the concrete backup path.
   - Preserve curl/HTTP error detail (`--fail-with-body`, stderr/status) instead of one generic message.
   - Download progress + cancellation, streaming hash verification, and bounded batch memory.
   - Canonicalize paths (resolve `..`, case, trailing separators/dots) for duplicate detection.
   - Clean stale `.bloodmc-download/.bloodmc-update/.bloodmc-backup` files at startup and rotate backups.
5. **Content-manager depth (M-5/M-6/M-7/M-8):** loader/classifier-aware file selection (skip `-sources`/`-javadoc`), resolve/preview/install required dependencies, compare published versions/dates to avoid downgrade prompts, and offer a world picker derived from `level-name`/`metadata.worlds` (install datapacks into the primary world). Add hash-based detection for manually installed plugins.
6. **BMC-002 remainder:** persist metadata + scan timestamp in `servers.json`, add the file-identity fingerprint cache and targeted invalidation.
7. **UI/data hygiene:** rename/remove server profiles in the UI (N-14); consider renaming the “Backend” status card to “Local service/Registry” (N-11); sign release manifests/EXE or otherwise distribute hashes out-of-band (M-17).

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
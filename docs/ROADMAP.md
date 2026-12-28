# Roadmap

BloodMC is a local-first Paper server manager. The desktop is built with Rust + GPUI; the backend is written in Blood and communicates over newline-delimited JSON-RPC.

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
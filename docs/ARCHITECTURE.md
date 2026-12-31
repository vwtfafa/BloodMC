# Architecture

BloodMC is one program written entirely in Blood. There is no separate backend process and no JSON-RPC.

| File | Content |
|---|---|
| `src/main.blood` | window entry, `mcp` stdio entry, background worker thread and poll pump |
| `src/view.blood` | all pages (`ui` package) |
| `src/state.blood`, `src/update.blood` | window state and message handling |
| `src/worker.blood` | jobs that run off the UI thread |
| `src/registry.blood` | `servers.json` (register, rename, duplicate, remove) |
| `src/paper.blood` | Paper API, server creation and updates |
| `src/metadata.blood` | scan of an existing server |
| `src/content.blood` | Modrinth plugins and datapacks (file selection, required dependencies, update checks) |
| `src/updater.blood` | self-update from GitHub releases |
| `src/net.blood` | HTTPS through the system `curl` (Blood's own TLS is not audited) |
| `src/java.blood` | Java runtime detection, Minecraft compatibility, JVM arguments |
| `src/settings.blood` | `.bloodmc/settings.json` load/save with defaults |
| `src/lifecycle.blood` | managed server processes: start/stop, console log cursor, commands, startup diagnostics |
| `src/logview.blood` | `logs/latest.log` path helpers for externally started servers |
| `src/backups.blood` | backups: zip create, profiles, rotation, verify, restore with pre-restore copy |
| `src/mcp_server.blood` | stdio JSON-RPC MCP server with fixed safe tools |
| `src/util.blood` | shared helpers (atomic writes, hashing, path canonicalization) |
| `src/*_tests.blood` | pure VM tests and MemFs/UI render tests |

The UI and worker communicate over in-process channels. Results come back as `Done` messages; the
poll pump schedules the next worker result and the console-log tail. Host effects (filesystem, process,
UI) are kept in the worker and exercised by the native tests in CI.

`BloodMC.exe mcp` (or `--mcp`) runs the MCP JSON-RPC loop on stdin/stdout before the UI starts.
stdout is reserved for protocol messages; diagnostics go to stderr.

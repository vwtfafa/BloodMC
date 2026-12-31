# Architecture

BloodMC is one program written entirely in Blood. There is no separate backend process and no JSON-RPC.

| File | Content |
|---|---|
| `src/main.blood` | window, background thread |
| `src/view.blood` | all pages (`ui` package) |
| `src/state.blood`, `src/update.blood` | window state and message handling |
| `src/worker.blood` | jobs that run off the UI thread |
| `src/registry.blood` | `servers.json` |
| `src/paper.blood` | Paper API, server creation and updates |
| `src/metadata.blood` | scan of an existing server |
| `src/content.blood` | Modrinth plugins and datapacks |
| `src/updater.blood` | self-update from GitHub releases |
| `src/net.blood` | HTTPS through the system `curl` (Blood's own TLS is not audited) |
| `src/java.blood` | Java runtime detection, Minecraft compatibility, JVM arguments (IMP-10) |
| `src/settings.blood` | `.bloodmc/settings.json` load/save with defaults (IMP-10) |

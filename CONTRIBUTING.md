# Contributing to BloodMC

Thanks for your interest in improving BloodMC! This guide covers everything you need to get a change merged.

BloodMC is a local-first Minecraft Paper server manager written 100% in **Blood** (toolchain **0.0.28**). There is no separate backend process, database, or cloud service — the whole app is one program with a background worker.

## Good first contributions

- Bug fixes and small UI/UX improvements in the six pages (Home, Servers, Content, Console, Backups, Settings).
- Tests for existing behavior (see `src/tests.blood`, `src/backups_tests.blood`).
- Documentation updates in `docs/` and `README.md`.
- Website improvements under `site/`.

For larger features, please open an issue first so we can agree on the design before you write a lot of code.

## Prerequisites

- **Blood 0.0.28** — see the [Blood repository](https://github.com/anomalyco/blood) for installation instructions.
- **Windows** (primary target): the Blood Windows archive; no extra toolchain beyond what Blood ships.
- **Linux**: clang 19+, `lld`, wgpu-native v29, and the Wayland/XCB, FreeType, HarfBuzz, and Fontconfig development packages (needed for the `ui` package).
- `curl` at runtime (already included in Windows 10 and later).

## Getting started

```sh
git clone https://github.com/vwtfafa/BloodMC.git
cd BloodMC
blood pkg fetch
blood check
blood test
```

Build the Windows executable:

```sh
blood build bloodmc.main -o BloodMC.exe
```

You can also check the current state of the project with:

```sh
blood --version
```

## Project layout

| Path | Purpose |
|---|---|
| `src/main.blood` | Window, background worker startup, `BloodMC.exe mcp` entry |
| `src/view.blood` | All UI pages |
| `src/state.blood`, `src/update.blood` | Window state and message handling |
| `src/worker.blood` | Jobs running off the UI thread |
| `src/registry.blood` | `servers.json` server registry |
| `src/paper.blood` | Paper API, server creation, Paper updates, EULA |
| `src/metadata.blood` | Scanning existing server folders |
| `src/content.blood` | Modrinth plugins and datapacks |
| `src/lifecycle.blood` | Server start/stop, console log tail, commands |
| `src/backups.blood` | Backup creation, listing, and restore |
| `src/mcp_server.blood` | Stdio MCP server |
| `src/updater.blood` | Self-update from GitHub releases |
| `src/net.blood` | HTTPS via system `curl` |
| `site/` | Static landing page, deployed to GitHub Pages by Actions |
| `docs/` | Architecture, roadmap, MCP policy, UX notes |

## Guidelines

- **Keep it local-first and single-process.** Do not introduce a separate backend service, database, or cloud dependency.
- **Safety first.**
  - Verify downloads (SHA-256 for Paper, SHA-512 for Modrinth content) before installing.
  - Install via temporary files/staging and atomic moves; never silently overwrite an existing JAR or config.
  - Create backups and keep a rollback path for destructive changes.
  - Never enable the EULA, start/stop a process, or update a JAR without explicit user action/confirmation.
- **MCP policy.** Follow [docs/MCP_TOOLS.md](docs/MCP_TOOLS.md): fixed tools only, no generic shell/process execution, stdout reserved for JSON-RPC (diagnostics go to stderr).
- **UI/UX.** Follow the principles in [docs/UX_REDESIGN.md](docs/UX_REDESIGN.md): show the next useful action, use plain labels, state confirmed status only, and provide clear empty states instead of fake controls.
- **Keep changes focused.** Match the existing style and structure of the surrounding code. Don't reformat unrelated files.
- **Add tests** for behavior changes where practical, and make sure `blood check` and `blood test` pass.
- **Site changes** live in `site/index.html`. Once merged to `main`, the `Deploy website` workflow publishes them to GitHub Pages automatically.

## Submitting a pull request

1. Fork the repository and create a branch from `main` (for example `feat/console-history` or `fix/registry-atomic-write`).
2. Make your change, including tests and docs where relevant.
3. Run `blood check` and `blood test` — CI runs the same checks on Linux and builds the Windows executable.
4. Commit with a clear message (for example `feat(console): add command history`).
5. Open a pull request and describe:
   - what problem it solves,
   - how you tested it,
   - any user-visible or safety implications.

By contributing, you agree that your contributions may be distributed as part of BloodMC.

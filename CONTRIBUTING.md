# Contributing to BloodMC

BloodMC is a local-first Minecraft Paper server manager written 100% in **Blood** (toolchain **0.0.30**). It is a single program with a background worker — no separate backend process, database, or cloud service.

Bug reports, fixes, documentation improvements, and website changes are all welcome. For larger features or UI changes, please open an issue first so the design can be agreed on before you spend time on a PR.

## Reporting bugs

- Search the [open and closed issues](https://github.com/vwtfafa/BloodMC/issues) first. If one already covers the problem, add your details there instead of opening a duplicate.
- Open one issue per problem and include:
  - your BloodMC version or commit,
  - your OS and `blood --version`,
  - steps to reproduce, expected behavior, and what actually happened,
  - relevant logs, error messages, or screenshots.
- Feature ideas are best raised as an issue describing the user-visible problem and the behavior you would like to see.

## Pull requests

These rules keep review manageable:

- **One problem per PR.** Fix one bug or add one focused change. Refactors, cleanup, and unrelated fixes belong in separate PRs.
- **Link the issue.** For a small, obvious fix, explain why no issue was needed. For anything larger, link the issue that shows the problem or the maintainer request that asked for it.
- **Use conventional commit titles** in plain language, for example:
  - `fix(console): keep log tail running after restart`
  - `feat(content): add datapack update check`
  - `docs: document BLOODMC_DATA_DIR`
- **Show how you verified it.** Say what you changed, what you ran (`blood check`, `blood test`, manual steps), and what you observed. "Tests pass" alone is not enough for a behavior change. Include before/after screenshots for UI changes.
- **Keep it mergeable.** Rebase on `main` if your PR conflicts.
- **Don't commit build output or local data** such as `BloodMC.exe`, `dist/`, or `.bloodmc/`.

## Development setup

Prerequisites:

- **Blood 0.0.30** — see the [Blood repository](https://github.com/anomalyco/blood).
- **Windows** (primary target): the Blood Windows archive. No additional toolchain is needed beyond what Blood ships.
- **Linux**: clang 19+, `lld`, wgpu-native v29, and the Wayland/XCB, FreeType, HarfBuzz, and Fontconfig development packages (for the `ui` package).
- `curl` at runtime (included in Windows 10 and later).

```console
git clone https://github.com/vwtfafa/BloodMC.git
cd BloodMC
blood pkg fetch
blood check
blood test
```

Build the Windows executable:

```console
blood build bloodmc.main -o BloodMC.exe
```

CI runs `blood check` and `blood test` on Linux and builds `BloodMC.exe` on Windows for every PR.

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

## Code guidelines

- **Stay local-first and single-process.** Do not introduce a separate backend service, database, or cloud dependency.
- **Safety first.**
  - Verify downloads (SHA-256 for Paper, SHA-512 for Modrinth content) before installing.
  - Install via temporary files/staging and atomic moves; never silently overwrite an existing JAR or config.
  - Create a backup and keep a rollback path for destructive changes.
  - Never enable the EULA, start/stop a process, or replace a JAR without explicit user action.
- **Follow the MCP policy** in [docs/MCP_TOOLS.md](docs/MCP_TOOLS.md): fixed tools only, no generic shell or process execution, and stdout reserved for JSON-RPC (diagnostics go to stderr).
- **Follow the UX principles** in [docs/UX_REDESIGN.md](docs/UX_REDESIGN.md): show the next useful action, use plain labels, only claim confirmed status, and show honest empty states instead of fake controls.
- **Match the surrounding code.** Keep changes focused and avoid reformatting unrelated files.
- **Add tests** for behavior changes where practical (see `src/tests.blood` and `src/backups_tests.blood`).
- **Website changes** go in `site/index.html`. Once merged to `main`, the `Deploy website` workflow publishes them to https://vwtfafa.github.io/BloodMC/ automatically.

## Review

Maintainers may push small fixups directly to your PR branch or ask for changes. A PR that stays inactive or conflicts for an extended period may be closed — feel free to reopen or submit a focused replacement when you are ready.

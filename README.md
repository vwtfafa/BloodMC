# BloodMC

A local-first Minecraft Paper server manager written 100% in **Blood** (0.0.30).

> Blood is pre-alpha and its Windows target is experimental.

**[Website](https://vwtfafa.github.io/BloodMC/)** · [Contributing](CONTRIBUTING.md) · [Security](.github/SECURITY.md) · [Documentation](docs/)

## Features

- Seven-page desktop app: **Home**, **Servers**, **Content**, **Console**, **Backups**, **Players**, and **Settings**.
- **Create or update a Paper server** – pick versions and builds from the official Paper API; name and target conflicts are checked before downloading, download progress and cancellation are reported, and downloads are SHA-256 and size verified before installation. New installs record the selected Paper build, start with `eula=false` until you explicitly accept the EULA, and attempt to roll back provisioned files if profile registration fails, reporting any leftovers.
- **Import an existing server** – scans the JAR, manifest, Paper build, `latest.log`, `server.properties`, plugins, worlds, and EULA state; metadata scans are cached in `meta-cache.json` and invalidated by file fingerprints.
- **Update Paper** – installs the latest stable build for the same Minecraft version with a JAR backup, rollback path, and build marker.
- **Server list and detail view** - search registered profiles and open a per-server detail view with Overview, `server.properties` and Players tabs plus quick actions to jump to Console, Backups, Content or Players with that server selected.
- **Edit `server.properties`** - validated inline editor for common server settings with atomic save and a backup of the previous file.
- **Manage plugins and datapacks** – search Modrinth, preview required and optional dependencies before confirmation, install with SHA-512 verification, live download progress and cancellation, staging, backup, and rollback; downgrade-safe update checks and batch updates through a managed content registry, with a world picker based on `level-name`.
- **Run servers** – start and stop servers launched by BloodMC, send commands, and follow the live console from either the BloodMC console log or Paper's `logs/latest.log`; includes command history, local echo, filter, pause/follow tail, copy, quick commands, startup diagnosis, port preflight, configurable stop timeout, and live RAM/uptime plus Server List Ping status.
- **Backups** – create, list, verify, delete, and restore per-server backups with slim/full profiles, automatic rotation, and a safety copy before restoring; restoring is gated on a stopped server and explicit confirmation.
- **Settings** – persistent Java runtime detection and compatibility check, memory/JVM flags (including Aikar flags and validated extra args), stop timeout, and backup retention.
- **MCP server (stdio)** – `BloodMC.exe mcp` exposes a fixed tool set over stdin/stdout (`server.list`, `server.scan`, `server.register`, `server.start`, `server.stop`, `backup.create`, `paper.versions`, `paper.builds`, `content.search`, `content.inventory`, plus compatibility aliases). Confirmed runtime actions require explicit confirmation, share a runtime lock, and cannot run while another BloodMC UI/runtime instance holds the lock. stdout is reserved for JSON-RPC; diagnostics go to stderr.
- **Self-update** - updates from GitHub releases on Windows with download progress/cancellation plus manifest, SHA-256, and size verification.
- **First-run onboarding** - imports `start.bat`/`start.sh` suggestions and automatically loads available Paper versions and builds.
- **Command palette** - press `Ctrl+K` (or `Cmd+K`) to search pages and server actions; `Ctrl+1`..`Ctrl+6` jump between the main pages.

Server profiles are stored in `servers.json` in `.bloodmc` next to the executable when that folder is writable; otherwise BloodMC falls back to the per-user data folder (`%LOCALAPPDATA%\BloodMC` on Windows). `BLOODMC_DATA_DIR` overrides the location. Settings and the metadata cache live in `settings.json` and `meta-cache.json` in the same data folder.
`curl` must be installed (part of Windows 10 and later). A Java runtime is required to start Paper servers; BloodMC detects installed runtimes and can use an override from Settings.

## Build

```
blood pkg fetch
blood check
blood test
blood build bloodmc.main -o BloodMC.exe
```

On Linux the window additionally needs clang 19+, wgpu-native v29 and the Wayland/XCB, FreeType,
HarfBuzz and Fontconfig development packages; see the `ui` package README.

## Website

The landing page lives in [`site/index.html`](site/index.html) and is deployed to GitHub Pages by the
[`Deploy website`](.github/workflows/pages.yml) workflow on every push to `main` that changes `site/`.

## Contributing

Bug reports, fixes, documentation, and website improvements are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md)
for issue and pull request rules, development setup, and code guidelines. Please report security issues
privately via [GitHub Security Advisories](https://github.com/vwtfafa/BloodMC/security/advisories/new).

See [Architecture](docs/ARCHITECTURE.md), [MCP tool policy](docs/MCP_TOOLS.md),
[the improvement plan](docs/IMPROVEMENT_PLAN.md) and [Roadmap](docs/ROADMAP.md).

## License

BloodMC is available under the [MIT License](LICENSE). Blood itself and its
bundled packages are distributed under their own licenses.

# BloodMC

A local-first Minecraft Paper server manager written 100% in **Blood** (0.0.28).

> Blood is pre-alpha and its Windows target is experimental.

**[Website](https://vwtfafa.github.io/BloodMC/)** · [Contributing](CONTRIBUTING.md) · [Security](.github/SECURITY.md) · [Documentation](docs/)

## Features

- Six-page desktop app: **Home**, **Servers**, **Content**, **Console**, **Backups**, and **Settings**.
- **Create a Paper server** – pick versions and builds from the official Paper API; downloads are SHA-256 and size verified, installed atomically, and start with `eula=false` until you explicitly accept the EULA.
- **Import an existing server** – scans the JAR, manifest, Paper build, `latest.log`, `server.properties`, plugins, worlds, and EULA state.
- **Update Paper** – installs the latest stable build for the same Minecraft version with a JAR backup, rollback path, and build marker.
- **Manage plugins and datapacks** – search Modrinth, install with SHA-512 verification, staging, backup, and rollback; check for updates and apply batch updates through a managed content registry.
- **Run servers** – start and stop servers launched by BloodMC, follow the live console log, send commands, and shut down gracefully with a forced-stop timeout.
- **Backups** – create, list, and restore per-server backups with a safety copy before restoring.
- **MCP server (stdio)** – `BloodMC.exe mcp` exposes a fixed tool set over stdin/stdout (`server.list`, `server.scan`, `server.register`, `paper.versions`, `paper.builds`, `content.search`, `content.inventory`). stdout is reserved for JSON-RPC; diagnostics go to stderr.
- **Self-update** – updates from GitHub releases on Windows with manifest, SHA-256, and size verification.

Server profiles are stored in `servers.json` in `.bloodmc` next to the executable, or in `BLOODMC_DATA_DIR`.
`curl` must be installed (part of Windows 10 and later). A Java runtime is required to start Paper servers.

## Build

```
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

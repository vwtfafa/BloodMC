# BloodMC

A local-first Minecraft Paper server manager written 100% in **Blood** (0.0.28).

> Blood is pre-alpha and its Windows target is experimental.

## Features

- Home, Servers, Content, Console, Backups and Settings pages (Console and Backups are placeholders).
- Create a Paper server (SHA-256 verified) or import an existing one; update Paper; accept the EULA.
- Search, install and update Modrinth plugins and datapacks (SHA-512 verified, backups, rollback).
- Self-updater from GitHub releases (Windows).

Server profiles are stored in `servers.json` in `.bloodmc` next to the executable, or in `BLOODMC_DATA_DIR`.
`curl` must be installed (part of Windows 10 and later).

## Build

```
blood check
blood test
blood build bloodmc.main -o BloodMC.exe
```

On Linux the window additionally needs clang 19+, wgpu-native v29 and the Wayland/XCB, FreeType,
HarfBuzz and Fontconfig development packages; see the `ui` package README.

### MCP (stdio)

`BloodMC.exe mcp` runs a fixed-tool [Model Context Protocol](https://modelcontextprotocol.io/)
JSON-RPC server over stdin/stdout (server list/register/scan, Paper versions/builds, Modrinth
search). stdout is reserved for JSON-RPC; diagnostics go to stderr. The authenticated localhost
HTTP transport and the full tool set in [MCP_TOOLS.md](docs/MCP_TOOLS.md) remain planned.

See [Architecture](docs/ARCHITECTURE.md), [MCP tool policy](docs/MCP_TOOLS.md),
[the improvement plan](docs/IMPROVEMENT_PLAN.md) and [Roadmap](docs/ROADMAP.md).

## License

BloodMC is available under the [MIT License](LICENSE). Blood itself and its
bundled packages are distributed under their own licenses.

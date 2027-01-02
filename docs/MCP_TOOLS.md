# MCP tools and safety

MCP is planned in two transports: stdio first, then Streamable HTTP bound to loopback by default.

## Implemented (stdio: `BloodMC.exe mcp`)

The stdio transport implements JSON-RPC `initialize`, `ping`, `tools/list`, and `tools/call` with a
fixed, safe tool set:

- `server.list` - registered server profiles
- `server.register` - register/update a server directory
- `server.scan` - scan a registered server directory (read-only; alias `server_status`)
- `paper.versions`, `paper.builds` - Paper API lookups
- `content.search` - Modrinth search (alias `plugin_search`)
- `content.inventory` - installed content of a server (alias `plugin_list`)
- `server.start`, `server.stop` - confirmed lifecycle actions for registered servers
- `backup.create` - confirmed ZIP backup for a stopped registered server
- `backup.list` - list ZIP backups for a registered server (alias `backup_list`)
- `server.logs` - bounded read-only tail of `logs/latest.log` or BloodMC console log (alias `server_logs`)
- `server.log_summary` - bounded read-only severity totals and deduplicated notable issues from `logs/latest.log` (alias `server_log_summary`)
- `server.cleanup_preview` - bounded read-only disk usage classification for safe, regenerable, review, and protected paths (alias `cleanup_preview`); never deletes files
- `content.check_updates` - check managed content updates for a registered server (alias `plugin_check_updates`)
- `server.restart` - confirmed stop/start lifecycle action for a registered server (alias `server_restart`)

Action tools require `"confirm": true`. The stdio and desktop processes share a
runtime lock; another process cannot start a second UI or MCP runtime. Server
start/stop/restart and backup creation are constrained to registered server
directories. Read-only directory tools also reject unregistered directories.

stdout is reserved for JSON-RPC messages; diagnostics go to stderr. There is no generic shell,
terminal, or arbitrary process-execution tool.

## Planned

### Read-only aliases

- `server_status`, `server_logs`, `server_log_summary`, `cleanup_preview`, `plugin_check_updates`, `backup_list`

### Tools requiring confirmation

- `server_start`, `server_stop`, `server_restart`, `plugin_update`, `backup_create`

### Streamable HTTP (loopback)

- Bind to 127.0.0.1 only, Bearer token, Origin validation; never expose publicly by default.

## Security requirements

- No generic shell, terminal, or arbitrary process-execution tool.
- Validate server IDs and constrain file access to registered server roots.
- Do not expose the HTTP transport publicly by default.
- Authenticate HTTP clients and validate Origin when applicable.
- Updates must verify the selected Modrinth project/file, Paper compatibility, Minecraft version, dependencies, and changelog.
- Never blindly overwrite an unknown plugin JAR. Create a backup and request approval before applying an update.

# MCP tools and safety

MCP is planned in two transports: stdio first, then Streamable HTTP bound to loopback by default.

## Read-only tools

- `server_list`
- `server_status`
- `server_logs`
- `plugin_list`
- `plugin_search`
- `plugin_check_updates`
- `backup_list`

## Tools requiring confirmation

- `server_start`
- `server_stop`
- `server_restart`
- `plugin_update`
- `backup_create`

## Security requirements

- No generic shell, terminal, or arbitrary process-execution tool.
- Validate server IDs and constrain file access to registered server roots.
- Do not expose the HTTP transport publicly by default.
- Authenticate HTTP clients and validate Origin when applicable.
- Updates must verify the selected Modrinth project/file, Paper compatibility, Minecraft version, dependencies, and changelog.
- Never blindly overwrite an unknown plugin JAR. Create a backup and request approval before applying an update.

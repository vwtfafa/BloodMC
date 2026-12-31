# Security Policy

## Supported versions

BloodMC is in early development. Security fixes are made on `main` and published in the latest build; older builds are not maintained.

## Reporting a vulnerability

**Do not open a public issue for security problems.**

Report vulnerabilities privately through [GitHub Security Advisories](https://github.com/vwtfafa/BloodMC/security/advisories/new). Please include:

- a description of the issue and its impact,
- steps to reproduce or a proof of concept,
- affected version, commit, or build,
- your OS and `blood --version` if relevant,
- any suggested fix or mitigation.

You will get an acknowledgement as soon as possible. Please give us a reasonable amount of time to investigate and ship a fix before disclosing the issue publicly.

## Scope

BloodMC manages local Minecraft servers and downloads files from Paper, Modrinth, and GitHub. Areas of particular interest include:

- bypassing SHA-256/SHA-512 or size verification of downloads,
- path traversal or writing outside a registered server directory,
- overwriting or replacing server files without backup/rollback or user confirmation,
- EULA or process actions happening without explicit user action,
- MCP tools escaping their fixed tool set or exposing stdout/shell/process execution,
- self-update accepting a tampered release manifest or executable,
- leaking local paths, tokens, or server data.

General bugs and feature requests belong in the public issue tracker.

# Paper Downloads API

BloodMC uses PaperMC's Fill Downloads REST API v3 for Paper version/build discovery and server JAR downloads.

Official reference: https://docs.papermc.io/misc/downloads-service/

## Required request behavior

- Base URL: `https://fill.papermc.io/v3`.
- Send `Accept: application/json`.
- Send a descriptive User-Agent identifying BloodMC and linking to its project page. Generic command-line User-Agent values are not sufficient.
- Apply request timeouts, handle non-success HTTP statuses, and surface API error messages without treating an error response as build metadata.
- Cache version/build listings for browsing, but revalidate the selected build immediately before creating or updating a server.

## Endpoints used

| Purpose | Request |
| --- | --- |
| Paper project and available versions | `GET /projects/paper` |
| Builds for a Minecraft version | `GET /projects/paper/versions/{version}/builds` |
| Specific build metadata | `GET /projects/paper/versions/{version}/builds/{build}` |

The project response groups available Minecraft versions by version family. Preserve the API's returned version order; do not sort version strings lexicographically.

Build responses identify a channel such as `STABLE`, `BETA`, or `ALPHA`. The default UI selection should be `STABLE`; other channels must be clearly labelled and explicitly selected.

## Download metadata

Read the server artifact from `downloads["server:default"]`. Use the API-provided values:

- `name`: suggested artifact filename.
- `size`: expected download size when present.
- `url`: exact download URL; do not construct it manually.
- `checksums.sha256`: expected SHA-256 digest.

Download to a temporary file in the target server directory, verify the SHA-256 digest, and only then move it into the final JAR path. Preserve the previous JAR until the new file has passed verification.

## EULA handling

Creating a server must write `eula.txt` with `eula=false` by default. The UI must show the official EULA and require a deliberate user confirmation before changing the setting to `eula=true`. Do not bundle EULA acceptance into a generic create-server action.

## Operational notes

- PaperMC's documentation warns against using unstable builds or automatic updaters in production environments.
- Do not assume a cached build remains available or that an old download URL can be reconstructed.
- A failed, cancelled, or checksum-mismatched download must leave the currently installed server JAR untouched.
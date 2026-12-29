# BloodMC UX Redesign

## Goal

Make BloodMC immediately understandable to a Minecraft server owner. Borrow useful interaction patterns from the Modrinth desktop app—clear navigation, strong search and filtering, readable project cards, and predictable detail views—while keeping BloodMC's own visual identity and native GPUI implementation.

This is a UX direction and implementation contract, not a proposal to copy Modrinth branding or assets.

## Product principles

1. Show the next useful action. Empty states explain what is missing and provide one primary action.
2. Progressive disclosure. Keep common actions visible; put advanced configuration behind clearly named sections.
3. Context first. Server-specific actions operate on an explicitly selected server, with its name and verified status visible.
4. Safe by default. Disruptive actions require clear confirmation and explain the impact.
5. Consistent language. Use plain labels such as Add server, Browse plugins, Installed, and Update available.
6. Fast to scan. Use consistent cards, status labels, spacing, and typography. Avoid walls of technical text.
7. Keyboard and accessibility. Provide visible focus, meaningful shortcuts, sensible tab order, and readable contrast.

## Information architecture

### Primary sidebar

- Home — overview and quick actions.
- Servers — registered servers, setup, import, and per-server details.
- Content — discover and manage plugins and datapacks.
- Console — process output and server controls when the backend supports them.
- Backups — backup history and restore workflows when implemented.
- Settings — application preferences, backend status, and updates.

Keep the selected destination visually obvious. Group secondary actions (Help, About, Updates) separately from main navigation.

### Home

The first screen should answer three questions without scrolling:
- Is the Blood backend connected?
- How many servers are registered, and what needs attention?
- What can I do next?

Recommended layout:
- Compact backend connection/status banner with a useful recovery action if offline.
- Server summary cards with name, directory, detected Minecraft/Paper version, and verified status where available.
- Primary actions: Add server, Import existing server, Browse plugins.
- A small Recent activity / attention needed area. Do not invent activity if no event history exists; show a useful empty state.

### Servers

Use a searchable server list with a clear selected-server detail view.

Each server row/card should show server name, directory (secondary and truncatable), detected software and Minecraft version if known, plugin count if known, and lifecycle state only when the backend can verify it.

The Add server flow should offer two clear paths:
1. Create a Paper server — guided steps: name and folder → Minecraft version → Paper build → review → create.
2. Import an existing server — choose folder → scan → review detected metadata → register.

Explain technical terms inline. Never imply that a server is running or stopped unless that state is actually known.

### Content (Modrinth-inspired)

Make this the most discovery-friendly area of the app.

Top-level structure:
- Search field with explicit search action and clear button.
- Content type selector: Plugins / Datapacks.
- Selected server control, always visible above install/update actions.
- Results area with consistent project cards.
- Installed content area separated from discovery results.

Project cards should prioritize project icon (with graceful fallback), title and author, short description, downloads and supported game versions/loaders when available, and a clear View details or Install action.

Project detail view should show compatibility, description, versions, and install destination before the user commits. Keep install actions disabled with a concise explanation until a valid target server is selected and required stopped-server confirmation is satisfied.

Installed content should support search/filter; clear labels Managed, Detected, Update available; version and install path as secondary details; per-item selection and visible bulk-update action; and a confirmation summary before applying updates.

Do not claim compatibility unless available Modrinth metadata supports it. Show Unknown rather than guessing.

### Console

Until live process output and lifecycle control are implemented, show a clear Not available yet state and explain which backend capability is missing. Do not present a fake terminal or nonfunctional controls.

When implemented, use readable monospace output, pause/auto-scroll controls, copy output, and clearly separated start/stop/restart actions with verified status.

### Backups

Until BMC-006 is implemented, show a roadmap-style empty state rather than a dead-end placeholder. When available, organize backups by server and timestamp, show size and completion status, and make restore a deliberate reviewed action.

### Settings

Group settings into General, Appearance, Backend, and Updates.

Keep updater status, release tag, commit, changelog, checksum verification, and restart action together. Explain when the complete executable must be downloaded; do not promise binary delta updates unless the release pipeline supports them.

## Visual direction: BloodMC

- Dark charcoal surfaces with restrained Blood red accents.
- Use red for primary actions and selected navigation, not every panel.
- Neutral surfaces for cards and inputs; clear border and hover/focus states.
- Consistent spacing, corner radii, heading hierarchy, and status colors.
- Reserve green for verified success/healthy states and amber for warnings.
- Avoid excessive gradients, glowing effects, and nested bordered boxes.
- Support a future light theme without hard-coding color choices throughout page logic.

## Shared UI building blocks

Implement reusable GPUI components before duplicating page-specific styling:
- AppShell — sidebar, page header, content region.
- SidebarItem — icon/label, selected and focus states.
- PageHeader — title, description, contextual actions.
- SearchField and FilterChip.
- Card and StatCard.
- StatusBadge.
- EmptyState — explanation plus primary action.
- PrimaryButton, SecondaryButton, DangerButton.
- ConfirmDialog / confirmation panel.
- LoadingState and ErrorState.

Keep components presentational where possible. Business logic, JSON-RPC calls, and state transitions remain in existing application/backend layers.

## Interaction and quality requirements

- Every visible control performs its labeled action or is visibly disabled with an explanation.
- Every async operation has loading, success, and error feedback.
- Preserve the existing Blood backend and JSON-RPC boundary; do not move server-management logic into the UI.
- Preserve existing functionality while extracting shared components.
- Avoid large one-shot rewrites of desktop/src/main.rs; migrate one screen at a time.
- Test at the current desktop size and a narrower window size. Prevent clipped navigation, overflowing cards, and inaccessible controls.
- Verify keyboard navigation and focus visibility.
- Keep user-facing copy clear; put technical diagnostics behind expandable details or a copyable error section.

## Recommended implementation sequence

1. Foundation: theme tokens, shared components, responsive AppShell, page header, sidebar.
2. Home: backend state, server summaries, and meaningful quick actions.
3. Servers: searchable list and guided create/import flows.
4. Content: Modrinth-inspired discovery cards, project details, installed-content filters, and safer bulk updates.
5. Settings: grouped sections and a clearer updater experience.
6. Console and Backups: implement only when backend capabilities are ready; keep honest empty states until then.

## Acceptance checklist

- A first-time user can identify backend state and add/import a server without reading source code.
- A user can tell which server is selected before installing or updating content.
- Search results and installed content are visually distinct.
- Every action has clear enabled/disabled, loading, success, and error states.
- No UI claims a server lifecycle state that the backend has not verified.
- Existing JSON-RPC behavior and server-management logic remain intact.
- The app remains usable at narrower window widths and with keyboard navigation.
# GPUI desktop

This directory will contain the Rust + GPUI desktop application.

Before pinning dependencies, verify the current GPUI API and Windows 11 support. Keep the desktop host minimal: UI, Blood child-process lifecycle, and JSON-RPC IPC only. Business logic belongs in the Blood backend.

BMC-001 starts with the desktop shell and backend health/registration integration.

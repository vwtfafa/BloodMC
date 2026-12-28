# GPUI desktop

The Rust + GPUI application shell is implemented in `src/main.rs`. IPC process management is isolated in `src/ipc.rs`.

## Build

~~~powershell
cargo check --workspace
cargo run -p bloodmc-desktop
~~~

The desktop looks for `target/bloodmc-backend.exe` at the workspace root. Set `BLOODMC_BACKEND` to use another backend executable. If the default executable is missing, it tries `blood run` from the `backend/` package directory.

The UI remains available when the backend cannot be started and shows the connection error on the Dashboard.

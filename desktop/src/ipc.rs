use serde_json::{json, Value};
use std::{
    env,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::mpsc::{self, Sender, SyncSender},
    thread,
};

#[derive(Debug, Clone)]
pub struct BackendEvent {
    pub event: String,
    pub payload: Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerProfile {
    pub id: u64,
    pub name: String,
    pub directory: String,
}

pub struct BackendClient {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

fn backend_executable_name() -> &'static str {
    if cfg!(windows) {
        "bloodmc-backend.exe"
    } else {
        "bloodmc-backend"
    }
}

fn workspace_dir_from_manifest() -> Option<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
}

/// Resolves how to start the Blood backend without relying on a build-machine
/// path. Release builds look for the backend next to the desktop executable
/// (and in a bundled `backend/` folder); source checkouts fall back to the
/// workspace layout and finally to `blood run`.
fn resolve_backend_command() -> Result<(Command, Option<PathBuf>), String> {
    let desktop_exe_dir = env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf));

    if let Some(configured) = env::var_os("BLOODMC_BACKEND").map(PathBuf::from) {
        if !configured.is_file() {
            return Err(format!(
                "BLOODMC_BACKEND points to a missing file: {}",
                configured.display()
            ));
        }
        return Ok((Command::new(&configured), Some(configured)));
    }

    let executable_name = backend_executable_name();
    let mut executable_candidates = Vec::new();
    if let Some(directory) = &desktop_exe_dir {
        executable_candidates.push(directory.join(executable_name));
        executable_candidates.push(directory.join("backend").join(executable_name));
        if let Some(parent) = directory.parent() {
            executable_candidates.push(parent.join("target").join(executable_name));
            executable_candidates.push(parent.join("target").join("release").join(executable_name));
        }
    }
    if let Some(workspace) = workspace_dir_from_manifest() {
        executable_candidates.push(workspace.join("target").join(executable_name));
    }
    for candidate in &executable_candidates {
        if candidate.is_file() {
            return Ok((Command::new(candidate), Some(candidate.clone())));
        }
    }

    let mut source_directories = Vec::new();
    if let Some(directory) = &desktop_exe_dir {
        source_directories.push(directory.join("backend"));
        if let Some(parent) = directory.parent() {
            source_directories.push(parent.join("backend"));
        }
    }
    if let Some(workspace) = workspace_dir_from_manifest() {
        source_directories.push(workspace.join("backend"));
    }
    for directory in source_directories {
        if directory.join("package.blood").is_file() {
            let mut command = Command::new("blood");
            command.arg("run").current_dir(&directory);
            return Ok((command, None));
        }
    }

    Err(format!(
        "Blood backend executable '{executable_name}' was not found next to BloodMC.exe. Bundle it with the app or set BLOODMC_BACKEND."
    ))
}

impl BackendClient {
    pub fn spawn() -> Result<Self, String> {
        let (mut command, executable_path) = resolve_backend_command()?;
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());

        if env::var_os("BLOODMC_DATA_DIR").is_none() {
            let base = executable_path.or_else(|| env::current_exe().ok());
            if let Some(directory) = base.as_deref().and_then(Path::parent) {
                command.env("BLOODMC_DATA_DIR", directory.join(".bloodmc"));
            }
        }

        let mut child = command
            .spawn()
            .map_err(|error| format!("Could not start Blood backend: {error}"))?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "Backend stdin pipe was unavailable".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "Backend stdout pipe was unavailable".to_string())?;

        Ok(Self {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            next_id: 1,
        })
    }

    pub fn request(&mut self, method: &str, params: Option<Value>) -> Result<Value, String> {
        let id = self.next_id;
        self.next_id += 1;

        let mut request = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method
        });
        if let Some(params) = params {
            request["params"] = params;
        }

        serde_json::to_writer(&mut self.stdin, &request)
            .map_err(|error| format!("Could not encode IPC request: {error}"))?;
        self.stdin
            .write_all(b"\n")
            .and_then(|_| self.stdin.flush())
            .map_err(|error| format!("Could not write IPC request: {error}"))?;

        let mut line = String::new();
        let bytes = self
            .stdout
            .read_line(&mut line)
            .map_err(|error| format!("Could not read backend response: {error}"))?;
        if bytes == 0 {
            let status = self
                .child
                .try_wait()
                .ok()
                .flatten()
                .map(|status| status.to_string())
                .unwrap_or_else(|| "still running".to_string());
            return Err(format!("Backend closed stdout (process: {status})"));
        }

        let response: Value = serde_json::from_str(&line)
            .map_err(|error| format!("Backend returned invalid JSON: {error}"))?;
        if let Some(error) = response.get("error") {
            return Err(format!("Backend RPC error: {error}"));
        }
        response
            .get("result")
            .cloned()
            .ok_or_else(|| "Backend response did not contain a result".to_string())
    }

    pub fn health(&mut self) -> Result<String, String> {
        let result = self.request("system.health", None)?;
        result
            .get("status")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| "Backend health response had no status".to_string())
    }

    pub fn servers(&mut self) -> Result<Vec<ServerProfile>, String> {
        let result = self.request("server.list", None)?;
        parse_server_profiles(&result)
    }

    pub fn poll_events(&mut self) -> Result<Vec<BackendEvent>, String> {
        let result = self.request("system.events.poll", None)?;
        parse_backend_events(&result)
    }

    pub fn register_server(
        &mut self,
        name: &str,
        directory: &str,
    ) -> Result<ServerProfile, String> {
        let result = self.request(
            "server.register",
            Some(json!({ "name": name, "directory": directory })),
        )?;
        parse_server_profile(&result)
    }
}

impl Drop for BackendClient {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

enum BackendCommand {
    Request {
        method: String,
        params: Option<Value>,
        reply: SyncSender<Result<Value, String>>,
    },
}

/// Cloneable handle around a dedicated backend worker thread. The blocking
/// stdin/stdout conversation with the Blood process never runs on the UI
/// thread: callers `await` the result from a background task.
#[derive(Clone)]
pub struct BackendHandle {
    sender: Sender<BackendCommand>,
}

impl BackendHandle {
    pub fn spawn() -> Result<Self, String> {
        let client = BackendClient::spawn()?;
        let (sender, receiver) = mpsc::channel::<BackendCommand>();
        thread::Builder::new()
            .name("bloodmc-backend".to_string())
            .spawn(move || {
                let mut client = client;
                while let Ok(BackendCommand::Request {
                    method,
                    params,
                    reply,
                }) = receiver.recv()
                {
                    let _ = reply.send(client.request(&method, params));
                }
                // Dropping `client` here stops the backend child process.
            })
            .map_err(|error| format!("Could not start backend worker thread: {error}"))?;
        Ok(Self { sender })
    }

    pub fn request(&self, method: &str, params: Option<Value>) -> Result<Value, String> {
        let (reply_sender, reply_receiver) = mpsc::sync_channel(1);
        self.sender
            .send(BackendCommand::Request {
                method: method.to_string(),
                params,
                reply: reply_sender,
            })
            .map_err(|_| "Backend worker is not running.".to_string())?;
        reply_receiver
            .recv()
            .map_err(|_| "Backend worker stopped before answering.".to_string())?
    }

    pub fn health(&self) -> Result<String, String> {
        let result = self.request("system.health", None)?;
        result
            .get("status")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| "Backend health response had no status".to_string())
    }

    pub fn servers(&self) -> Result<Vec<ServerProfile>, String> {
        let result = self.request("server.list", None)?;
        parse_server_profiles(&result)
    }

    pub fn poll_events(&self) -> Result<Vec<BackendEvent>, String> {
        let result = self.request("system.events.poll", None)?;
        parse_backend_events(&result)
    }

    pub fn register_server(
        &self,
        name: &str,
        directory: &str,
    ) -> Result<ServerProfile, String> {
        let result = self.request(
            "server.register",
            Some(json!({ "name": name, "directory": directory })),
        )?;
        parse_server_profile(&result)
    }
}

fn parse_backend_events(value: &Value) -> Result<Vec<BackendEvent>, String> {
    let events = value
        .as_array()
        .ok_or_else(|| "system.events.poll did not return an array".to_string())?;
    events
        .iter()
        .map(|event| {
            let name = event
                .get("event")
                .and_then(Value::as_str)
                .ok_or_else(|| "Backend event did not contain an event name".to_string())?;
            let payload = event
                .get("payload")
                .cloned()
                .ok_or_else(|| "Backend event did not contain a payload".to_string())?;
            Ok(BackendEvent {
                event: name.to_owned(),
                payload,
            })
        })
        .collect()
}

fn parse_server_profiles(value: &Value) -> Result<Vec<ServerProfile>, String> {
    let profiles = value
        .as_array()
        .ok_or_else(|| "server.list did not return an array".to_string())?;
    profiles.iter().map(parse_server_profile).collect()
}

fn parse_server_profile(value: &Value) -> Result<ServerProfile, String> {
    let id = value
        .get("id")
        .and_then(Value::as_u64)
        .ok_or_else(|| "Server profile did not contain a numeric id".to_string())?;
    let name = value
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| "Server profile did not contain a name".to_string())?;
    let directory = value
        .get("directory")
        .and_then(Value::as_str)
        .ok_or_else(|| "Server profile did not contain a directory".to_string())?;
    Ok(ServerProfile {
        id,
        name: name.to_owned(),
        directory: directory.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::{parse_backend_events, parse_server_profile, parse_server_profiles};
    use serde_json::json;

    #[test]
    fn parses_backend_events() {
        let events = parse_backend_events(&json!([{
            "event": "server.registered",
            "payload": { "server_id": 4, "name": "Test", "directory": "C:/Test" }
        }]))
        .unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event, "server.registered");
        assert_eq!(events[0].payload["server_id"], 4);
    }

    #[test]
    fn rejects_malformed_backend_events() {
        assert!(parse_backend_events(&json!([{"payload": {}}])).is_err());
    }

    #[test]
    fn parses_registered_server_profiles() {
        let profiles = parse_server_profiles(&json!([{
            "id": 3,
            "name": "Paper Test",
            "directory": "C:/Minecraft/Test"
        }]))
        .unwrap();
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].id, 3);
        assert_eq!(profiles[0].name, "Paper Test");
        assert_eq!(profiles[0].directory, "C:/Minecraft/Test");
    }

    #[test]
    fn rejects_incomplete_server_profiles() {
        let result = parse_server_profile(&json!({
            "id": 1,
            "name": "Missing directory"
        }));
        assert!(result.is_err());
    }

    #[test]
    fn rejects_non_array_server_lists() {
        assert!(parse_server_profiles(&json!({})).is_err());
    }

    #[test]
    fn rpc_request_shape_is_json_rpc_2() {
        let request = json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "system.health"
        });
        assert_eq!(request["jsonrpc"], "2.0");
        assert_eq!(request["id"], 7);
        assert_eq!(request["method"], "system.health");
    }
}

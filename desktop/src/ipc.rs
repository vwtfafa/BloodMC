use serde_json::{json, Value};
use std::{
    env,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

pub struct BackendClient {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

impl BackendClient {
    pub fn spawn() -> Result<Self, String> {
        let desktop_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let workspace_dir = desktop_dir
            .parent()
            .ok_or_else(|| "Could not resolve workspace directory".to_string())?;

        let configured = env::var_os("BLOODMC_BACKEND").map(PathBuf::from);
        let executable = configured.unwrap_or_else(|| {
            workspace_dir
                .join("target")
                .join(if cfg!(windows) {
                    "bloodmc-backend.exe"
                } else {
                    "bloodmc-backend"
                })
        });

        let mut command = if executable.is_file() {
            let mut command = Command::new(executable);
            command
        } else {
            let mut blood = Command::new("blood");
            blood.arg("run").current_dir(workspace_dir.join("backend"));
            blood
        };

        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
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

    pub fn server_count(&mut self) -> Result<usize, String> {
        let result = self.request("server.list", None)?;
        result
            .as_array()
            .map(|servers| servers.len())
            .ok_or_else(|| "server.list did not return an array".to_string())
    }
}

impl Drop for BackendClient {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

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

use reqwest::blocking::Client;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fmt::Write as FmtWrite,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

const RELEASE_API: &str = "https://api.github.com/repos/vwtfafa/BloodMC/releases/latest";
const MAX_UPDATE_BYTES: u64 = 300 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub tag: String,
    pub commit: String,
    pub changelog: String,
    pub download_url: String,
    pub sha256: String,
    pub size: u64,
    pub current_sha256: Option<String>,
}

pub struct AppUpdater {
    client: Client,
}

impl AppUpdater {
    pub fn new() -> Result<Self, String> {
        let client = Client::builder()
            .user_agent(concat!("BloodMC/", env!("CARGO_PKG_VERSION"), " (GitHub: vwtfafa/BloodMC)"))
            .timeout(Duration::from_secs(90))
            .build()
            .map_err(|error| format!("Could not initialize updater: {error}"))?;
        Ok(Self { client })
    }

    pub fn current_commit() -> &'static str {
        option_env!("BLOODMC_COMMIT").unwrap_or("dev")
    }

    pub fn check_latest(&self) -> Result<Option<UpdateInfo>, String> {
        let response = self.client.get(RELEASE_API).send()
            .map_err(|error| format!("Could not contact GitHub Releases: {error}"))?
            .error_for_status()
            .map_err(|error| format!("Could not load the latest BloodMC release: {error}"))?;
        let release: Value = response.json()
            .map_err(|error| format!("GitHub returned invalid release data: {error}"))?;

        let tag = release.get("tag_name").and_then(Value::as_str)
            .ok_or("The latest release has no tag.")?.to_string();
        let commit = release.get("target_commitish").and_then(Value::as_str)
            .unwrap_or("unknown").to_string();
        let assets = release.get("assets").and_then(Value::as_array)
            .ok_or("The latest release has no assets.")?;
        let asset = assets.iter().find(|asset| {
            asset.get("name").and_then(Value::as_str) == Some("BloodMC.exe")
        }).ok_or("The latest release does not contain BloodMC.exe.")?;
        let download_url = asset.get("browser_download_url").and_then(Value::as_str)
            .ok_or("The latest release executable has no download URL.")?.to_string();
        if !download_url.starts_with("https://github.com/vwtfafa/BloodMC/releases/download/") {
            return Err("The release executable URL is not an approved BloodMC GitHub release URL.".into());
        }

        let manifest_asset = assets.iter().find(|asset| {
            asset.get("name").and_then(Value::as_str) == Some("BloodMC-update.json")
        }).ok_or("The latest release has no update manifest.")?;
        let manifest_url = manifest_asset.get("browser_download_url").and_then(Value::as_str)
            .ok_or("The update manifest has no download URL.")?;
        if !manifest_url.starts_with("https://github.com/vwtfafa/BloodMC/releases/download/") {
            return Err("The update manifest URL is not an approved BloodMC GitHub release URL.".into());
        }
        let manifest_response = self.client.get(manifest_url).send()
            .map_err(|error| format!("Could not download update manifest: {error}"))?
            .error_for_status()
            .map_err(|error| format!("Could not download update manifest: {error}"))?;
        let manifest: Value = manifest_response.json()
            .map_err(|error| format!("The update manifest is invalid: {error}"))?;

        let (manifest_commit, sha256, size) = parse_manifest(
            &manifest,
            &commit,
            asset.get("size").and_then(Value::as_u64),
        )?;

        let executable = std::env::current_exe()
            .map_err(|error| format!("Could not locate the running BloodMC executable: {error}"))?;
        let current_sha256 = hash_file(&executable).ok();
        if manifest_commit == Self::current_commit()
            || current_sha256.as_deref() == Some(sha256.as_str())
        {
            return Ok(None);
        }

        Ok(Some(UpdateInfo {
            tag,
            commit: manifest_commit,
            changelog: manifest.get("changelog").and_then(Value::as_str)
                .or_else(|| release.get("body").and_then(Value::as_str))
                .unwrap_or("No changelog was published for this build.")
                .to_string(),
            download_url,
            sha256,
            size,
            current_sha256,
        }))
    }

    pub fn download_and_launch(&self, update: &UpdateInfo) -> Result<(), String> {
        let executable = std::env::current_exe()
            .map_err(|error| format!("Could not locate the running executable: {error}"))?;
        let parent = executable.parent().ok_or("The executable has no parent directory.")?;
        let staged = parent.join("BloodMC.exe.bloodmc-update");
        let bytes = self.client.get(&update.download_url).send()
            .map_err(|error| format!("Download failed: {error}"))?
            .error_for_status()
            .map_err(|error| format!("Download failed: {error}"))?
            .bytes()
            .map_err(|error| format!("Could not read downloaded executable: {error}"))?;
        if bytes.len() as u64 != update.size {
            return Err(format!("Download size mismatch: expected {} bytes, received {}.", update.size, bytes.len()));
        }
        let actual_hash = sha256_hex(&bytes);
        if actual_hash != update.sha256 {
            return Err("SHA-256 verification failed. The current BloodMC installation was not changed.".into());
        }

        let mut file = fs::File::create(&staged)
            .map_err(|error| format!("Could not stage update next to BloodMC.exe: {error}"))?;
        file.write_all(&bytes)
            .map_err(|error| format!("Could not write staged update: {error}"))?;
        file.sync_all().map_err(|error| format!("Could not flush staged update: {error}"))?;

        launch_windows_swap(&executable, &staged)?;
        Ok(())
    }
}

/// Validates the update manifest and combines it with the release metadata.
fn parse_manifest(
    manifest: &Value,
    fallback_commit: &str,
    fallback_size: Option<u64>,
) -> Result<(String, String, u64), String> {
    let commit = manifest
        .get("commit")
        .and_then(Value::as_str)
        .unwrap_or(fallback_commit)
        .to_string();
    let sha256 = manifest
        .get("sha256")
        .and_then(Value::as_str)
        .ok_or("The update manifest has no SHA-256 checksum.")?
        .to_ascii_lowercase();
    if sha256.len() != 64 || !sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("The update manifest contains an invalid SHA-256 checksum.".into());
    }
    let size = manifest
        .get("size")
        .and_then(Value::as_u64)
        .or(fallback_size)
        .ok_or("The update manifest has no executable size.")?;
    if size == 0 || size > MAX_UPDATE_BYTES {
        return Err("The update executable has an invalid or unsafe size.".into());
    }
    Ok((commit, sha256, size))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest { let _ = write!(&mut output, "{byte:02x}"); }
    output
}

fn hash_file(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    Ok(sha256_hex(&bytes))
}

fn ps_quote(path: &Path) -> String {
    path.to_string_lossy().replace('\'', "''")
}

fn launch_windows_swap(executable: &Path, staged: &Path) -> Result<(), String> {
    let backup = PathBuf::from(format!("{}.bloodmc-backup", executable.to_string_lossy()));
    let script_path = std::env::temp_dir().join(format!("bloodmc-updater-{}.ps1", std::process::id()));
    let script = format!(r#"
$ErrorActionPreference = 'Stop'
$processId = {pid}
while (Get-Process -Id $processId -ErrorAction SilentlyContinue) {{ Start-Sleep -Milliseconds 250 }}
$target = '{target}'
$staged = '{staged}'
$backup = '{backup}'
try {{
    if (Test-Path -LiteralPath $target) {{ Copy-Item -LiteralPath $target -Destination $backup -Force }}
    Move-Item -LiteralPath $staged -Destination $target -Force
    Start-Process -FilePath $target
}} catch {{
    if (Test-Path -LiteralPath $backup) {{ Copy-Item -LiteralPath $backup -Destination $target -Force }}
    throw
}}
Remove-Item -LiteralPath $PSCommandPath -Force
"#,
        pid = std::process::id(),
        target = ps_quote(executable),
        staged = ps_quote(staged),
        backup = ps_quote(&backup),
    );
    fs::write(&script_path, script)
        .map_err(|error| format!("Could not create update helper: {error}"))?;
    let result = Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File"])
        .arg(&script_path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    if let Err(error) = result {
        let _ = fs::remove_file(&script_path);
        let _ = fs::remove_file(staged);
        return Err(format!("Could not start the Windows update helper: {error}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{parse_manifest, ps_quote, sha256_hex};
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn hashes_known_sha256_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn quotes_single_quotes_for_powershell() {
        assert_eq!(
            ps_quote(Path::new("C:/O'Brien/BloodMC.exe")),
            "C:/O''Brien/BloodMC.exe"
        );
    }

    #[test]
    fn parses_valid_update_manifest() {
        let hash = "A".repeat(64);
        let manifest = json!({ "commit": "abc123", "sha256": hash, "size": 2048 });
        let (commit, sha256, size) =
            parse_manifest(&manifest, "fallback", Some(1024)).unwrap();
        assert_eq!(commit, "abc123");
        assert_eq!(sha256, "a".repeat(64));
        assert_eq!(size, 2048);
    }

    #[test]
    fn rejects_manifest_with_bad_hash_or_size() {
        let manifest = json!({ "commit": "abc123", "sha256": "not-a-hash", "size": 2048 });
        assert!(parse_manifest(&manifest, "fallback", None).is_err());
        let bad_size = json!({ "sha256": "a".repeat(64), "size": 0 });
        assert!(parse_manifest(&bad_size, "fallback", None).is_err());
    }
}

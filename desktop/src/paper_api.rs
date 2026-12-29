use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fmt::Write as _,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
    cmp::Ordering,
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const API_BASE: &str = "https://fill.papermc.io/v3";
const USER_AGENT: &str = "BloodMC/0.1.0 (https://github.com/vwtfafa/BloodMC)";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaperDownload {
    pub name: String,
    pub url: String,
    pub sha256: String,
    pub size: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaperBuild {
    pub id: u64,
    pub channel: String,
    pub download: PaperDownload,
}

struct CacheEntry {
    expires_at: Instant,
    value: Value,
}

/// Small in-memory TTL cache for Paper metadata. Download actions must still
/// resolve the selected build again immediately before downloading it.
pub struct PaperApi {
    client: reqwest::blocking::Client,
    cache: Mutex<HashMap<String, CacheEntry>>,
}

impl PaperApi {
    pub fn new() -> Result<Self, String> {
        let client = reqwest::blocking::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(12))
            .build()
            .map_err(|error| format!("Could not initialize Paper API client: {error}"))?;
        Ok(Self {
            client,
            cache: Mutex::new(HashMap::new()),
        })
    }

    pub fn versions(&self) -> Result<Vec<String>, String> {
        let value = self.get_json("projects/paper", Duration::from_secs(600))?;
        parse_versions(&value)
    }

    pub fn builds(&self, version: &str) -> Result<Vec<PaperBuild>, String> {
        self.builds_with_cache(version, true)
    }

    /// Fetches the build list without consulting the browsing cache. Update
    /// actions use this so a freshly published build is never hidden by a
    /// stale cached list.
    fn builds_fresh(&self, version: &str) -> Result<Vec<PaperBuild>, String> {
        self.builds_with_cache(version, false)
    }

    fn builds_with_cache(&self, version: &str, use_cache: bool) -> Result<Vec<PaperBuild>, String> {
        validate_version(version)?;
        let path = format!("projects/paper/versions/{version}/builds");
        let value = if use_cache {
            self.get_json(&path, Duration::from_secs(120))?
        } else {
            self.fetch_json(&path)?
        };
        parse_builds(&value)
    }

    /// Re-fetches a selected build without using the browsing cache.
    pub fn resolve_build(&self, version: &str, build: u64) -> Result<PaperBuild, String> {
        validate_version(version)?;
        let path = format!("projects/paper/versions/{version}/builds/{build}");
        let value = self.fetch_json(&path)?;
        parse_build(&value)
    }

    /// Downloads a freshly resolved Paper build into an empty directory,
    /// verifies the published SHA-256, and writes an unaccepted EULA file.
    pub fn create_server_files(
        &self,
        version: &str,
        build_id: u64,
        directory: &Path,
    ) -> Result<PaperBuild, String> {
        let build = self.resolve_build(version, build_id)?;
        let file_name = Path::new(&build.download.name)
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| "Paper API returned an invalid JAR filename.".to_string())?;
        if file_name != build.download.name || file_name.is_empty() {
            return Err("Paper API returned an unsafe JAR filename.".to_string());
        }

        let download_url = reqwest::Url::parse(&build.download.url)
            .map_err(|error| format!("Paper API returned an invalid download URL: {error}"))?;
        if download_url.scheme() != "https"
            || download_url.host_str() != Some("fill-data.papermc.io")
        {
            return Err("Paper API returned an unexpected download host.".to_string());
        }
        if build.download.sha256.len() != 64
            || !build.download.sha256.chars().all(|character| character.is_ascii_hexdigit())
        {
            return Err("Paper API returned an invalid SHA-256 checksum.".to_string());
        }

        if directory.exists() {
            if !directory.is_dir() {
                return Err("The selected server path is not a directory.".to_string());
            }
            let mut entries = fs::read_dir(directory)
                .map_err(|error| format!("Could not inspect server directory: {error}"))?;
            if entries.next().is_some() {
                return Err("Choose an empty directory to create a new server.".to_string());
            }
        } else {
            fs::create_dir_all(directory)
                .map_err(|error| format!("Could not create server directory: {error}"))?;
        }

        let jar_path = directory.join(file_name);
        let suffix = unique_suffix();
        let temp_path = directory.join(format!(".{file_name}.{suffix}.bloodmc-download"));
        download_verified(
            &self.client,
            download_url,
            &build.download.sha256,
            build.download.size,
            &temp_path,
        )
        .map_err(|error| format!("Paper download failed: {error}"))?;

        if let Err(error) = fs::rename(&temp_path, &jar_path) {
            let _ = fs::remove_file(&temp_path);
            return Err(format!("Could not install verified Paper JAR: {error}"));
        }

        let eula_path = directory.join("eula.txt");
        let eula_temp = directory.join(format!(".eula.txt.{suffix}.bloodmc-tmp"));
        if let Err(error) = fs::write(&eula_temp, "# By changing the setting below to TRUE you are indicating your agreement to the EULA (https://aka.ms/MinecraftEULA).\neula=false\n") {
            let _ = fs::remove_file(&eula_temp);
            let _ = fs::remove_file(&jar_path);
            return Err(format!("Could not create EULA file: {error}"));
        }
        if let Err(error) = fs::rename(&eula_temp, &eula_path) {
            let _ = fs::remove_file(&eula_temp);
            let _ = fs::remove_file(&jar_path);
            return Err(format!("Could not install EULA file: {error}"));
        }

        Ok(build)
    }

    /// Installs the newest stable build for the same Minecraft version.
    /// The previous JAR is retained as a rollback backup.
    pub fn update_server_jar(
        &self,
        version: &str,
        installed_build: u64,
        jar_name: &str,
        directory: &Path,
    ) -> Result<PaperBuild, String> {
        if Path::new(jar_name).file_name().and_then(|name| name.to_str()) != Some(jar_name)
            || !jar_name.to_ascii_lowercase().ends_with(".jar")
        {
            return Err("The installed server JAR name is invalid.".to_string());
        }
        let latest = self.builds_fresh(version)?
            .into_iter()
            .find(|build| build.channel.eq_ignore_ascii_case("STABLE"))
            .ok_or_else(|| "No stable Paper build is currently available.".to_string())?;
        if latest.id <= installed_build {
            return Err(format!("Paper is already up to date (build {installed_build})."));
        }
        let fresh = self.resolve_build(version, latest.id)?;
        let url = reqwest::Url::parse(&fresh.download.url)
            .map_err(|error| format!("Paper API returned an invalid download URL: {error}"))?;
        if url.scheme() != "https" || url.host_str() != Some("fill-data.papermc.io") {
            return Err("Paper API returned an unexpected download host.".to_string());
        }
        if fresh.download.sha256.len() != 64
            || !fresh.download.sha256.chars().all(|character| character.is_ascii_hexdigit())
        {
            return Err("Paper API returned an invalid SHA-256 checksum.".to_string());
        }

        let target = directory.join(jar_name);
        if !target.is_file() {
            return Err("The installed Paper JAR could not be found; scan the server again.".to_string());
        }
        let suffix = unique_suffix();
        let temp = directory.join(format!(".{jar_name}.{suffix}.bloodmc-update"));
        // Keep every update rollback file: include the previous build and a
        // timestamp so consecutive updates never block on an existing backup.
        let backup = directory.join(format!(
            "{jar_name}.build-{installed_build}.bloodmc-backup-{suffix}"
        ));
        download_verified(
            &self.client,
            url,
            &fresh.download.sha256,
            fresh.download.size,
            &temp,
        )
        .map_err(|error| format!("Paper update download failed: {error}"))?;

        fs::rename(&target, &backup)
            .map_err(|error| { let _ = fs::remove_file(&temp); format!("Could not back up current JAR: {error}") })?;
        if let Err(error) = fs::rename(&temp, &target) {
            let _ = fs::rename(&backup, &target);
            let _ = fs::remove_file(&temp);
            return Err(format!("Could not install update; previous JAR was restored: {error}"));
        }
        let marker = directory.join(".bloodmc-paper-build");
        if let Err(error) = fs::write(&marker, format!("{jar_name}|{}\n", fresh.id)) {
            let _ = fs::remove_file(&target);
            let _ = fs::rename(&backup, &target);
            return Err(format!("Could not save installed build metadata; previous JAR was restored: {error}"));
        }
        Ok(fresh)
    }

    fn fetch_json(&self, path: &str) -> Result<Value, String> {
        let url = format!("{API_BASE}/{path}");
        self.client
            .get(url)
            .header(reqwest::header::ACCEPT, "application/json")
            .send()
            .and_then(reqwest::blocking::Response::error_for_status)
            .and_then(reqwest::blocking::Response::json::<Value>)
            .map_err(|error| format!("Paper API request failed: {error}"))
    }

    fn get_json(&self, path: &str, ttl: Duration) -> Result<Value, String> {
        {
            let cache = self
                .cache
                .lock()
                .map_err(|_| "Paper API cache is unavailable.".to_string())?;
            if let Some(entry) = cache.get(path) {
                if entry.expires_at > Instant::now() {
                    return Ok(entry.value.clone());
                }
            }
        }

        let value = self.fetch_json(path)?;

        let mut cache = self
            .cache
            .lock()
            .map_err(|_| "Paper API cache is unavailable.".to_string())?;
        cache.insert(
            path.to_string(),
            CacheEntry {
                expires_at: Instant::now() + ttl,
                value: value.clone(),
            },
        );
        Ok(value)
    }
}

fn validate_version(version: &str) -> Result<(), String> {
    if version.is_empty()
        || !version
            .chars()
            .all(|character| character.is_ascii_digit() || character == '.')
    {
        return Err("Invalid Minecraft version.".to_string());
    }
    Ok(())
}

fn unique_suffix() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}

/// Streams a download into a uniquely named temporary file, enforces the
/// published size when available, and verifies the SHA-256 checksum. Any
/// failure removes the temporary file so a later retry can start cleanly.
fn download_verified(
    client: &reqwest::blocking::Client,
    url: reqwest::Url,
    expected_sha256: &str,
    expected_size: Option<u64>,
    temp_path: &Path,
) -> Result<(), String> {
    let mut response = client
        .get(url)
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .map_err(|error| format!("request failed: {error}"))?;
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temp_path)
        .map_err(|error| format!("could not create temporary file: {error}"))?;
    if let Err(error) = std::io::copy(&mut response, &mut output) {
        drop(output);
        let _ = fs::remove_file(temp_path);
        return Err(format!("could not write download: {error}"));
    }
    if let Err(error) = output.flush() {
        drop(output);
        let _ = fs::remove_file(temp_path);
        return Err(format!("could not flush download: {error}"));
    }
    drop(output);

    let metadata = match fs::metadata(temp_path) {
        Ok(metadata) => metadata,
        Err(error) => {
            let _ = fs::remove_file(temp_path);
            return Err(format!("could not inspect downloaded file: {error}"));
        }
    };
    if let Some(expected) = expected_size {
        if metadata.len() != expected {
            let _ = fs::remove_file(temp_path);
            return Err(format!(
                "size mismatch: expected {expected} bytes, got {}",
                metadata.len()
            ));
        }
    }

    let actual = match sha256_file(temp_path) {
        Ok(hash) => hash,
        Err(error) => {
            let _ = fs::remove_file(temp_path);
            return Err(error);
        }
    };
    if !actual.eq_ignore_ascii_case(expected_sha256) {
        let _ = fs::remove_file(temp_path);
        return Err("SHA-256 verification failed; nothing was changed".to_string());
    }
    Ok(())
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path)
        .map_err(|error| format!("could not open downloaded file for verification: {error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("could not read downloaded file: {error}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(sha256_hex(&hasher.finalize()))
}

fn parse_versions(value: &Value) -> Result<Vec<String>, String> {
    let groups = value
        .get("versions")
        .and_then(Value::as_object)
        .ok_or_else(|| "Paper API response did not contain version groups.".to_string())?;

    let mut versions = Vec::new();
    for group in groups.values() {
        let entries = group
            .as_array()
            .ok_or_else(|| "Paper API returned an invalid version group.".to_string())?;
        for entry in entries {
            let version = entry
                .as_str()
                .ok_or_else(|| "Paper API returned a non-string version.".to_string())?;
            if !versions.iter().any(|existing| existing == version) {
                versions.push(version.to_string());
            }
        }
    }
    versions.sort_by(|left, right| compare_versions(right, left));
    Ok(versions)
}

fn compare_versions(left: &str, right: &str) -> Ordering {
    let left_parts = left.split('.').filter_map(|part| part.parse::<u64>().ok());
    let right_parts = right.split('.').filter_map(|part| part.parse::<u64>().ok());
    let mut left_parts = left_parts;
    let mut right_parts = right_parts;
    loop {
        match (left_parts.next(), right_parts.next()) {
            (Some(left), Some(right)) => match left.cmp(&right) {
                Ordering::Equal => continue,
                ordering => return ordering,
            },
            (Some(_), None) => return Ordering::Greater,
            (None, Some(_)) => return Ordering::Less,
            (None, None) => return Ordering::Equal,
        }
    }
}

fn parse_builds(value: &Value) -> Result<Vec<PaperBuild>, String> {
    let builds = value
        .as_array()
        .ok_or_else(|| "Paper API did not return a build list.".to_string())?;
    let mut parsed = builds.iter().map(parse_build).collect::<Result<Vec<_>, _>>()?;
    parsed.sort_by_key(|build| std::cmp::Reverse(build.id));
    Ok(parsed)
}

fn parse_build(value: &Value) -> Result<PaperBuild, String> {
    let id = value
        .get("id")
        .and_then(Value::as_u64)
        .ok_or_else(|| "Paper build did not contain a numeric ID.".to_string())?;
    let channel = value
        .get("channel")
        .and_then(Value::as_str)
        .ok_or_else(|| "Paper build did not contain a channel.".to_string())?;
    let download = value
        .get("downloads")
        .and_then(|downloads| downloads.get("server:default"))
        .ok_or_else(|| "Paper build did not contain the default server download.".to_string())?;
    let name = download
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| "Paper download did not contain a filename.".to_string())?;
    let url = download
        .get("url")
        .and_then(Value::as_str)
        .ok_or_else(|| "Paper download did not contain a URL.".to_string())?;
    let sha256 = download
        .get("checksums")
        .and_then(|checksums| checksums.get("sha256"))
        .and_then(Value::as_str)
        .ok_or_else(|| "Paper download did not contain a SHA-256 checksum.".to_string())?;
    let size = download.get("size").and_then(Value::as_u64);

    Ok(PaperBuild {
        id,
        channel: channel.to_string(),
        download: PaperDownload {
            name: name.to_string(),
            url: url.to_string(),
            sha256: sha256.to_string(),
            size,
        },
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest { let _ = write!(&mut output, "{byte:02x}"); }
    output
}

#[cfg(test)]
mod tests {
    use super::{parse_build, parse_builds, parse_versions};

    #[test]
    fn parses_and_sorts_paper_versions_numerically() {
        let value = serde_json::json!({
            "versions": {
                "26": ["26.1", "26.3", "26.2"],
                "1.21": ["1.21.1", "1.21.11"]
            }
        });
        let versions = parse_versions(&value).unwrap();
        assert_eq!(versions, ["26.3", "26.2", "26.1", "1.21.11", "1.21.1"]);
    }

    #[test]
    fn parses_build_download_metadata_and_checksum() {
        let value = serde_json::json!({
            "id": 232,
            "channel": "STABLE",
            "downloads": {
                "server:default": {
                    "name": "paper-1.21.4-232.jar",
                    "url": "https://fill-data.papermc.io/example.jar",
                    "size": 1234,
                    "checksums": { "sha256": "abc123" }
                }
            }
        });
        let build = parse_build(&value).unwrap();
        assert_eq!(build.id, 232);
        assert_eq!(build.channel, "STABLE");
        assert_eq!(build.download.sha256, "abc123");
        assert_eq!(build.download.size, Some(1234));
    }

    #[test]
    fn sorts_builds_newest_first() {
        let build = |id| serde_json::json!({
            "id": id,
            "channel": "STABLE",
            "downloads": { "server:default": {
                "name": "paper.jar",
                "url": "https://example.invalid/paper.jar",
                "checksums": { "sha256": "abc" }
            }}
        });
        let builds = parse_builds(&serde_json::json!([build(4), build(12), build(8)])).unwrap();
        assert_eq!(builds.iter().map(|item| item.id).collect::<Vec<_>>(), [12, 8, 4]);
    }

    #[test]
    fn rejects_build_without_checksum() {
        let value = serde_json::json!({
            "id": 1,
            "channel": "STABLE",
            "downloads": { "server:default": {
                "name": "paper.jar",
                "url": "https://example.invalid/paper.jar"
            }}
        });
        assert!(parse_build(&value).is_err());
    }
}

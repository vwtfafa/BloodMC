use std::{
    collections::HashMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::SystemTime,
};
use zip::ZipArchive;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerMetadata {
    pub server_type: String,
    pub minecraft_version: Option<String>,
    pub jar_name: Option<String>,
    pub paper_build: Option<u64>,
    pub plugin_count: usize,
    pub has_server_properties: bool,
    pub eula_accepted: bool,
    pub worlds: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Fingerprint {
    root: Option<(u64, u128)>,
    jar: Option<(String, u64, u128)>,
    properties: Option<(u64, u128)>,
    eula: Option<(u64, u128)>,
    plugins: Option<(u64, u128)>,
    paper_build_marker: Option<(u64, u128)>,
    version_history: Option<(u64, u128)>,
    world_markers: Vec<String>,
}

#[derive(Clone, Default)]
pub struct ServerMetadataScanner {
    cache: Arc<Mutex<HashMap<PathBuf, (Fingerprint, ServerMetadata)>>>,
}

impl ServerMetadataScanner {
    pub fn scan(&self, directory: &Path) -> Result<ServerMetadata, String> {
        let canonical = directory.canonicalize()
            .map_err(|error| format!("Could not open server directory: {error}"))?;
        if !canonical.is_dir() {
            return Err("The selected path is not a directory.".to_string());
        }
        let fingerprint = fingerprint(&canonical)?;
        if let Ok(cache) = self.cache.lock() {
            if let Some((cached_fingerprint, metadata)) = cache.get(&canonical) {
                if cached_fingerprint == &fingerprint {
                    return Ok(metadata.clone());
                }
            }
        }
        let metadata = inspect(&canonical, &fingerprint)?;
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(canonical, (fingerprint, metadata.clone()));
        }
        Ok(metadata)
    }

    pub fn invalidate(&self, directory: &Path) {
        if let Ok(path) = directory.canonicalize() {
            if let Ok(mut cache) = self.cache.lock() {
                cache.remove(&path);
            }
        }
    }
}

fn stamp(path: &Path) -> Option<(u64, u128)> {
    let metadata = fs::metadata(path).ok()?;
    let modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH)
        .duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_nanos();
    Some((metadata.len(), modified))
}

fn jar_priority(name: &str) -> u8 {
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("paper")
        || lower.starts_with("purpur")
        || lower.starts_with("spigot")
        || lower.starts_with("craftbukkit")
        || lower.starts_with("minecraft_server")
    {
        0
    } else {
        1
    }
}

fn version_key(version: &str) -> Vec<u64> {
    version
        .split('.')
        .filter_map(|part| part.parse::<u64>().ok())
        .collect()
}

/// Picks the most plausible server JAR when a folder contains several JARs:
/// known server JARs beat unknown ones, then the higher version/build wins.
fn prefer_jar(candidate: &str, current: &str) -> bool {
    let candidate_priority = jar_priority(candidate);
    let current_priority = jar_priority(current);
    if candidate_priority != current_priority {
        return candidate_priority < current_priority;
    }
    let (_, candidate_version, candidate_build) = detect_jar(Some(candidate));
    let (_, current_version, current_build) = detect_jar(Some(current));
    let candidate_version_key = candidate_version.as_deref().map(version_key).unwrap_or_default();
    let current_version_key = current_version.as_deref().map(version_key).unwrap_or_default();
    match candidate_version_key.cmp(&current_version_key) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => match candidate_build.cmp(&current_build) {
            std::cmp::Ordering::Greater => true,
            std::cmp::Ordering::Less => false,
            std::cmp::Ordering::Equal => candidate < current,
        },
    }
}

/// Reads `level-name` from `server.properties` when the file exists.
fn configured_level_name(directory: &Path) -> Option<String> {
    let contents = fs::read_to_string(directory.join("server.properties")).ok()?;
    contents.lines().find_map(|line| {
        let line = line.trim();
        if line.starts_with('#') {
            return None;
        }
        let (key, value) = line.split_once('=')?;
        if key.trim() != "level-name" {
            return None;
        }
        let value = value.trim();
        if value.is_empty() || value.contains('/') || value.contains('\\') {
            None
        } else {
            Some(value.to_string())
        }
    })
}

fn fingerprint(directory: &Path) -> Result<Fingerprint, String> {
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("Could not inspect server directory: {error}"))?;
    let mut jar = None;
    for entry in entries {
        let entry = entry.map_err(|error| format!("Could not read directory entry: {error}"))?;
        let path = entry.path();
        if path.is_file() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.to_ascii_lowercase().ends_with(".jar")
                && !name.starts_with('.')
                && !name.to_ascii_lowercase().contains("installer")
            {
                let (size, modified) = stamp(&path).unwrap_or_default();
                let better = jar
                    .as_ref()
                    .map(|(old_name, _, _): &(String, u64, u128)| prefer_jar(&name, old_name))
                    .unwrap_or(true);
                if better {
                    jar = Some((name, size, modified));
                }
            }
        }
    }
    let root = stamp(directory);
    let properties = stamp(&directory.join("server.properties"));
    let eula = stamp(&directory.join("eula.txt"));
    let plugins = stamp(&directory.join("plugins"));
    let paper_build_marker = stamp(&directory.join(".bloodmc-paper-build"));
    let version_history = stamp(&directory.join("version_history.json"));
    let mut world_markers = Vec::new();
    if let Some(level_name) = configured_level_name(directory) {
        world_markers.push(level_name);
    }
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() && path.join("level.dat").is_file() {
                if let Some(name) = path.file_name().and_then(|value| value.to_str()) {
                    world_markers.push(name.to_string());
                }
            }
        }
    }
    world_markers.sort();
    world_markers.dedup();
    Ok(Fingerprint { root, jar, properties, eula, plugins, paper_build_marker, version_history, world_markers })
}

fn inspect(directory: &Path, fingerprint: &Fingerprint) -> Result<ServerMetadata, String> {
    let jar_name = fingerprint.jar.as_ref().map(|(name, _, _)| name.clone());
    let jar_path = jar_name.as_ref().map(|name| directory.join(name));
    let (jar_type, jar_version, jar_build) = jar_path.as_deref()
        .map(|path| detect_jar_contents(path, jar_name.as_deref()))
        .unwrap_or_else(|| detect_jar(jar_name.as_deref()));
    let (history_type, history_version, history_build) = detect_version_history(directory);
    let server_type = if jar_type != "Unknown" {
        jar_type
    } else {
        history_type.unwrap_or_else(|| "Unknown".to_string())
    };
    let minecraft_version = jar_version.or(history_version);
    let detected_build = jar_build.or(history_build);
    let paper_build = fs::read_to_string(directory.join(".bloodmc-paper-build")).ok()
        .and_then(|value| value.trim().split_once('|').and_then(|(jar, build)| {
            (Some(jar) == jar_name.as_deref()).then(|| build.parse::<u64>().ok()).flatten()
        }))
        .or(detected_build);
    let plugin_count = fs::read_dir(directory.join("plugins")).ok()
        .map(|entries| entries.filter_map(Result::ok)
            .filter(|entry| entry.path().is_file()
                && entry.path().extension().is_some_and(|ext| ext.eq_ignore_ascii_case("jar")))
            .count())
        .unwrap_or(0);
    let eula_accepted = fs::read_to_string(directory.join("eula.txt")).ok()
        .is_some_and(|text| text.lines().any(|line| {
            let line = line.trim();
            !line.starts_with('#') && line.eq_ignore_ascii_case("eula=true")
        }));
    Ok(ServerMetadata {
        server_type,
        minecraft_version,
        jar_name,
        paper_build,
        plugin_count,
        has_server_properties: fingerprint.properties.is_some(),
        eula_accepted,
        worlds: fingerprint.world_markers.clone(),
    })
}

fn detect_jar(name: Option<&str>) -> (String, Option<String>, Option<u64>) {
    let Some(name) = name else { return ("Unknown".to_string(), None, None) };
    let lower = name.to_ascii_lowercase();
    let server_type = if lower.starts_with("paper") { "Paper" }
        else if lower.starts_with("purpur") { "Purpur" }
        else if lower.starts_with("spigot") { "Spigot" }
        else if lower.starts_with("craftbukkit") { "CraftBukkit" }
        else if lower.starts_with("minecraft_server.") || lower.starts_with("minecraft_server-") { "Vanilla" }
        else { "Unknown" };
    // A version may be followed by another dash-delimited build number or
    // directly by ".jar" (as in Purpur's common naming scheme).
    let version = name.split(|character: char| !character.is_ascii_digit() && character != '.')
        .map(|part| part.trim_matches('.'))
        .find(|part| {
            part.matches('.').count() >= 1
                && part.split('.').all(|segment| !segment.is_empty() && segment.chars().all(|c| c.is_ascii_digit()))
        })
        .map(str::to_string);
    let build = if server_type == "Paper" {
        name.strip_suffix(".jar")
            .and_then(|stem| stem.rsplit('-').next())
            .and_then(|part| part.parse::<u64>().ok())
    } else { None };
    (server_type.to_string(), version, build)
}


fn detect_jar_contents(path: &Path, name: Option<&str>) -> (String, Option<String>, Option<u64>) {
    let named = detect_jar(name);
    if named.0 != "Unknown" { return named; }
    let file = match fs::File::open(path) { Ok(file) => file, Err(_) => return named };
    let mut archive = match ZipArchive::new(file) { Ok(archive) => archive, Err(_) => return named };
    let mut manifest = String::new();
    if let Ok(mut entry) = archive.by_name("META-INF/MANIFEST.MF") {
        let _ = entry.read_to_string(&mut manifest);
    }
    let lower = manifest.to_ascii_lowercase();
    let has_entry = |archive: &mut ZipArchive<fs::File>, entry: &str| archive.by_name(entry).is_ok();
    let server_type = if lower.contains("implementation-title: purpur") || lower.contains("name: purpur") {
        "Purpur"
    } else if lower.contains("implementation-title: paper") || lower.contains("name: paper")
        || has_entry(&mut archive, "io/papermc/paperclip/Paperclip.class")
        || has_entry(&mut archive, "io/papermc/paperclip/Main.class")
    {
        "Paper"
    } else if lower.contains("implementation-title: spigot") || lower.contains("name: spigot") {
        "Spigot"
    } else if lower.contains("implementation-title: craftbukkit") || lower.contains("name: craftbukkit") {
        "CraftBukkit"
    } else if has_entry(&mut archive, "net/minecraft/server/Main.class") {
        "Vanilla"
    } else {
        "Unknown"
    };
    let version = ["Implementation-Version", "Specification-Version"].iter().find_map(|key| {
        manifest.lines().find_map(|line| {
            let (field, value) = line.split_once(':')?;
            field.trim().eq_ignore_ascii_case(key).then(|| extract_version(value))
        }).flatten()
    }).or_else(|| name.and_then(|name| detect_jar(Some(name)).1));
    (server_type.to_string(), version, None)
}

fn extract_version(value: &str) -> Option<String> {
    value.split(|character: char| !character.is_ascii_digit() && character != '.')
        .find(|part| part.matches('.').count() >= 1
            && part.split('.').all(|segment| !segment.is_empty() && segment.chars().all(|c| c.is_ascii_digit())))
        .map(str::to_string)
}

/// Minecraft writes `version_history.json` with a `currentVersion` string such
/// as `git-Paper-232 (MC: 1.21.4)` or `git-Spigot-... (MC: 1.20.1)`. When the
/// server JAR is named generically (for example `server.jar`), this file is
/// the most reliable way to identify the implementation, version and build.
fn detect_version_history(directory: &Path) -> (Option<String>, Option<String>, Option<u64>) {
    let Ok(contents) = fs::read_to_string(directory.join("version_history.json")) else {
        return (None, None, None);
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&contents) else {
        return (None, None, None);
    };
    let Some(current) = value.get("currentVersion").and_then(|value| value.as_str()) else {
        return (None, None, None);
    };
    let lower = current.to_ascii_lowercase();
    let server_type = if lower.contains("paper") {
        Some("Paper".to_string())
    } else if lower.contains("purpur") {
        Some("Purpur".to_string())
    } else if lower.contains("spigot") {
        Some("Spigot".to_string())
    } else if lower.contains("craftbukkit") || lower.contains("bukkit") {
        Some("CraftBukkit".to_string())
    } else if extract_version(current).is_some() {
        Some("Vanilla".to_string())
    } else {
        None
    };
    let version = extract_version(current);
    let build = ["git-paper-", "paper-"]
        .iter()
        .find_map(|marker| lower.split_once(marker).and_then(|(_, rest)| {
            rest.split(|character: char| !character.is_ascii_digit())
                .next()
                .and_then(|digits| (!digits.is_empty()).then(|| digits.parse::<u64>().ok()).flatten())
        }));
    (server_type, version, build)
}

#[cfg(test)]
mod tests {
    use super::{detect_jar, ServerMetadataScanner};
    use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

    fn temp_dir() -> PathBuf {
        let id = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("bloodmc-metadata-{id}"));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn detects_server_types_and_versions_from_jar_names() {
        assert_eq!(detect_jar(Some("paper-1.21.4-232.jar")), ("Paper".into(), Some("1.21.4".into()), Some(232)));
        assert_eq!(detect_jar(Some("purpur-1.20.6.jar")), ("Purpur".into(), Some("1.20.6".into()), None));
        assert_eq!(detect_jar(Some("server.jar")), ("Unknown".into(), None, None));
        assert_eq!(detect_jar(Some("minecraft_server.1.20.6.jar")), ("Vanilla".into(), Some("1.20.6".into()), None));
    }

    #[test]
    fn detects_configured_world_from_server_properties() {
        let directory = temp_dir();
        fs::write(directory.join("paper-1.21.4-232.jar"), b"jar").unwrap();
        fs::write(directory.join("server.properties"), "level-name=CustomWorld\n").unwrap();
        fs::create_dir_all(directory.join("CustomWorld")).unwrap();
        fs::write(directory.join("CustomWorld").join("level.dat"), b"world").unwrap();
        let scanner = ServerMetadataScanner::default();
        let metadata = scanner.scan(&directory).unwrap();
        assert_eq!(metadata.worlds, vec!["CustomWorld".to_string()]);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn reads_unknown_jar_identity_from_version_history() {
        let directory = temp_dir();
        fs::write(directory.join("server.jar"), b"not a zip").unwrap();
        fs::write(
            directory.join("version_history.json"),
            r#"{"currentVersion":"git-Paper-232 (MC: 1.21.4)"}"#,
        )
        .unwrap();
        let scanner = ServerMetadataScanner::default();
        let metadata = scanner.scan(&directory).unwrap();
        assert_eq!(metadata.server_type, "Paper");
        assert_eq!(metadata.minecraft_version.as_deref(), Some("1.21.4"));
        assert_eq!(metadata.paper_build, Some(232));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn scans_and_reuses_cached_metadata_until_files_change() {
        let directory = temp_dir();
        fs::write(directory.join("paper-1.21.4-232.jar"), b"jar").unwrap();
        fs::write(directory.join("eula.txt"), "eula=true\n").unwrap();
        fs::create_dir_all(directory.join("plugins")).unwrap();
        fs::write(directory.join("plugins").join("Example.jar"), b"plugin").unwrap();
        let scanner = ServerMetadataScanner::default();
        let first = scanner.scan(&directory).unwrap();
        assert_eq!(first.server_type, "Paper");
        assert_eq!(first.minecraft_version.as_deref(), Some("1.21.4"));
        assert!(first.eula_accepted);
        assert_eq!(first.plugin_count, 1);
        fs::remove_dir_all(directory).unwrap();
    }
}

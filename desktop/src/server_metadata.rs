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
    jar: Option<(String, u64, u128)>,
    properties: Option<(u64, u128)>,
    eula: Option<(u64, u128)>,
    plugins: Option<(u64, u128)>,
    paper_build_marker: Option<(u64, u128)>,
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
                if jar.as_ref().map(|(old_name, _, _): &(String, u64, u128)| name < *old_name).unwrap_or(true) {
                    jar = Some((name, size, modified));
                }
            }
        }
    }
    let properties = stamp(&directory.join("server.properties"));
    let eula = stamp(&directory.join("eula.txt"));
    let plugins = stamp(&directory.join("plugins"));
    let paper_build_marker = stamp(&directory.join(".bloodmc-paper-build"));
    let mut world_markers = Vec::new();
    for world in ["world", "world_nether", "world_the_end"] {
        if directory.join(world).is_dir() {
            world_markers.push(world.to_string());
        }
    }
    Ok(Fingerprint { jar, properties, eula, plugins, paper_build_marker, world_markers })
}

fn inspect(directory: &Path, fingerprint: &Fingerprint) -> Result<ServerMetadata, String> {
    let jar_name = fingerprint.jar.as_ref().map(|(name, _, _)| name.clone());
    let jar_path = jar_name.as_ref().map(|name| directory.join(name));
    let (server_type, minecraft_version, detected_build) = jar_path.as_deref()
        .map(|path| detect_jar_contents(path, jar_name.as_deref()))
        .unwrap_or_else(|| detect_jar(jar_name.as_deref()));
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

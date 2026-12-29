use reqwest::blocking::Client;
use serde_json::{json, Value};
use sha2::{Digest, Sha512};
use std::{
    fmt::Write as _,
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use zip::ZipArchive;

const API: &str = "https://api.modrinth.com/v2";
const USER_AGENT: &str = "BloodMC/0.1.0 (https://github.com/vwtfafa/BloodMC)";
const MAX_DOWNLOAD_BYTES: usize = 256 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentKind {
    Plugin,
    Datapack,
}

impl ContentKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Plugin => "plugin",
            Self::Datapack => "datapack",
        }
    }

    fn install_dir(self) -> &'static str {
        match self {
            Self::Plugin => "plugins",
            Self::Datapack => "datapacks",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModrinthProject {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub downloads: u64,
    pub icon_url: Option<String>,
    pub kind: ContentKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledContent {
    pub id: String,
    pub project_id: Option<String>,
    pub project_slug: Option<String>,
    pub project_title: String,
    pub kind: ContentKind,
    pub version_id: Option<String>,
    pub version_number: Option<String>,
    pub filename: String,
    pub install_path: String,
    pub sha512: Option<String>,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub dependencies: Vec<String>,
    pub installed_at: u64,
    pub managed: bool,
    pub update_available: bool,
}

#[derive(Debug, Clone)]
struct DownloadPlan {
    record_id: String,
    target: PathBuf,
    previous_target: Option<PathBuf>,
    filename: String,
    bytes: Vec<u8>,
    hash: String,
    new_version_id: String,
    new_version_number: String,
    project_id: String,
    project_slug: String,
    project_title: String,
    kind: ContentKind,
    game_versions: Vec<String>,
    loaders: Vec<String>,
    dependencies: Vec<String>,
}

pub struct ContentManager {
    client: Client,
}

impl ContentManager {
    pub fn new() -> Result<Self, String> {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .timeout(std::time::Duration::from_secs(45))
            .build()
            .map_err(|error| format!("Could not create Modrinth client: {error}"))?;
        Ok(Self { client })
    }

    pub fn search(&self, query: &str, kind: ContentKind) -> Result<Vec<ModrinthProject>, String> {
        let mut search_url = reqwest::Url::parse(&format!("{API}/search"))
            .map_err(|error| format!("Invalid Modrinth search URL: {error}"))?;
        search_url.query_pairs_mut()
            .append_pair("query", query)
            .append_pair("limit", "40");
        let response = self.client
            .get(search_url)
            .send()
            .map_err(|error| format!("Modrinth search failed: {error}"))?
            .error_for_status()
            .map_err(|error| format!("Modrinth search returned an error: {error}"))?;
        let body: Value = response.json()
            .map_err(|error| format!("Could not read Modrinth search response: {error}"))?;
        let hits = body.get("hits").and_then(Value::as_array)
            .ok_or_else(|| "Modrinth search response did not contain project results.".to_string())?;
        let mut results = Vec::new();
        for hit in hits {
            let types = hit.get("all_project_types").and_then(Value::as_array);
            let matches = types.is_some_and(|values| values.iter().any(|value| value.as_str() == Some(kind.as_str())));
            if !matches {
                continue;
            }
            let Some(id) = hit.get("project_id").and_then(Value::as_str) else { continue };
            let Some(slug) = hit.get("slug").and_then(Value::as_str) else { continue };
            let title = hit.get("title").and_then(Value::as_str).unwrap_or(slug);
            results.push(ModrinthProject {
                id: id.to_string(),
                slug: slug.to_string(),
                title: title.to_string(),
                description: hit.get("description").and_then(Value::as_str).unwrap_or("").to_string(),
                downloads: hit.get("downloads").and_then(Value::as_u64).unwrap_or(0),
                icon_url: hit.get("icon_url").and_then(Value::as_str).map(str::to_string),
                kind,
            });
        }
        Ok(results)
    }

    pub fn inventory(&self, server: &Path) -> Result<Vec<InstalledContent>, String> {
        let root = server.canonicalize()
            .map_err(|error| format!("Could not open server directory: {error}"))?;
        if !root.is_dir() {
            return Err("The selected server path is not a directory.".to_string());
        }
        let mut records = load_registry(&root)?;
        // Drop stale managed records whose file was removed outside BloodMC so
        // they do not linger forever as "Managed" entries.
        records.retain(|record| {
            if !record.managed {
                return true;
            }
            match safe_join(&root, &record.install_path) {
                Ok(path) => path.is_file() || path.is_dir(),
                Err(_) => false,
            }
        });
        let mut known_paths: Vec<String> = records.iter().map(|record| record.install_path.clone()).collect();

        // Discover unmanaged plugin JARs as well as BloodMC-managed entries.
        let plugins = root.join("plugins");
        if plugins.is_dir() {
            for entry in fs::read_dir(&plugins).map_err(|error| error.to_string())? {
                let entry = entry.map_err(|error| error.to_string())?;
                let path = entry.path();
                if !path.is_file() || !has_extension(&path, "jar") { continue; }
                let relative = relative_string(&root, &path)?;
                if known_paths.iter().any(|known| known == &relative) { continue; }
                let filename = entry.file_name().to_string_lossy().to_string();
                let (detected_name, detected_version) = read_plugin_metadata(&path);
                records.push(InstalledContent {
                    id: format!("unmanaged:{}", relative),
                    project_id: None,
                    project_slug: None,
                    project_title: detected_name.unwrap_or_else(|| filename.trim_end_matches(".jar").to_string()),
                    kind: ContentKind::Plugin,
                    version_id: None,
                    version_number: detected_version,
                    filename,
                    install_path: relative.clone(),
                    sha512: None,
                    game_versions: Vec::new(),
                    loaders: Vec::new(),
                    dependencies: Vec::new(),
                    installed_at: 0,
                    managed: false,
                    update_available: false,
                });
                known_paths.push(relative);
            }
        }

        // Scan datapack files and directories in each detected world's datapacks folder.
        for world in discover_worlds(&root)? {
            let datapacks = world.join("datapacks");
            if !datapacks.is_dir() { continue; }
            for entry in fs::read_dir(&datapacks).map_err(|error| error.to_string())? {
                let entry = entry.map_err(|error| error.to_string())?;
                let path = entry.path();
                let is_pack = path.is_dir() || has_extension(&path, "zip");
                if !is_pack { continue; }
                let relative = relative_string(&root, &path)?;
                if known_paths.iter().any(|known| known == &relative) { continue; }
                let filename = entry.file_name().to_string_lossy().to_string();
                let (description, pack_format) = read_datapack_metadata(&path);
                records.push(InstalledContent {
                    id: format!("unmanaged:{}", relative),
                    project_id: None,
                    project_slug: None,
                    project_title: description.unwrap_or_else(|| filename.trim_end_matches(".zip").to_string()),
                    kind: ContentKind::Datapack,
                    version_id: None,
                    version_number: pack_format.map(|format| format!("pack_format {format}")),
                    filename,
                    install_path: relative.clone(),
                    sha512: None,
                    game_versions: Vec::new(),
                    loaders: Vec::new(),
                    dependencies: Vec::new(),
                    installed_at: 0,
                    managed: false,
                    update_available: false,
                });
                known_paths.push(relative);
            }
        }
        records.sort_by(|a, b| a.kind.as_str().cmp(b.kind.as_str()).then(a.project_title.to_lowercase().cmp(&b.project_title.to_lowercase())));
        Ok(records)
    }

    pub fn install(
        &self,
        server: &Path,
        project_id: &str,
        kind: ContentKind,
        minecraft_version: Option<&str>,
        loader: Option<&str>,
        world: Option<&str>,
    ) -> Result<InstalledContent, String> {
        let root = server.canonicalize().map_err(|error| error.to_string())?;
        let existing = load_registry(&root)?.into_iter().find(|record| {
            record.managed
                && record.kind == kind
                && record.project_id.as_deref() == Some(project_id)
                && (kind == ContentKind::Plugin || world_from_path(&record.install_path) == world)
        });
        let plan = self
            .resolve_download(
                &root,
                project_id,
                kind,
                minecraft_version,
                loader,
                world,
                existing.as_ref(),
            )?
            .ok_or_else(|| "The latest compatible version is already installed.".to_string())?;
        let record_id = plan.record_id.clone();
        apply_batch(&root, vec![plan])?;
        let records = load_registry(&root)?;
        records
            .into_iter()
            .find(|record| record.id == record_id)
            .ok_or_else(|| {
                "Installed content was written, but its registry entry could not be reloaded."
                    .to_string()
            })
    }

    pub fn check_updates(
        &self,
        server: &Path,
        minecraft_version: Option<&str>,
        loader: Option<&str>,
    ) -> Result<Vec<InstalledContent>, String> {
        let root = server.canonicalize().map_err(|error| error.to_string())?;
        let mut records = self.inventory(&root)?;
        for record in records.iter_mut().filter(|record| record.managed) {
            let Some(project_id) = record.project_id.as_deref() else { continue };
            let url = format!("{API}/project/{project_id}/version");
            let versions: Vec<Value> = self.client.get(&url).send()
                .map_err(|error| format!("Could not check updates for {}: {error}", record.project_title))?
                .error_for_status().map_err(|error| error.to_string())?
                .json().map_err(|error| error.to_string())?;
            if let Some(latest) = find_compatible_version(&versions, minecraft_version, loader, record.kind) {
                let latest_id = latest.get("id").and_then(Value::as_str);
                record.update_available = latest_id.is_some() && latest_id != record.version_id.as_deref();
            }
        }
        Ok(records)
    }

    pub fn update_many(
        &self,
        server: &Path,
        record_ids: &[String],
        minecraft_version: Option<&str>,
        loader: Option<&str>,
    ) -> Result<usize, String> {
        if record_ids.is_empty() {
            return Err("Select at least one managed plugin or datapack to update.".to_string());
        }
        let root = server.canonicalize().map_err(|error| error.to_string())?;
        let records = load_registry(&root)?;
        let mut plans = Vec::new();
        let mut total_download_bytes = 0usize;
        for id in record_ids {
            let record = records.iter().find(|record| record.id == *id)
                .ok_or_else(|| format!("Managed content record '{id}' was not found."))?;
            if !record.managed {
                return Err(format!("'{}' is not managed by BloodMC and cannot be updated automatically.", record.project_title));
            }
            let project_id = record.project_id.as_deref()
                .ok_or_else(|| format!("'{}' has no Modrinth project ID.", record.project_title))?;
            match self.resolve_download(
                &root, project_id, record.kind, minecraft_version, loader,
                world_from_path(&record.install_path), Some(record),
            ) {
                Ok(Some(plan)) => {
                    total_download_bytes = total_download_bytes.saturating_add(plan.bytes.len());
                    if total_download_bytes > 1024 * 1024 * 1024 {
                        return Err("The selected batch exceeds the 1 GiB download safety limit.".to_string());
                    }
                    plans.push(plan);
                },
                Ok(None) => {}
                Err(error) => return Err(error),
            }
        }
        if plans.is_empty() { return Ok(0); }
        let count = plans.len();
        apply_batch(&root, plans)?;
        Ok(count)
    }

    fn resolve_download(
        &self,
        root: &Path,
        project_id: &str,
        kind: ContentKind,
        minecraft_version: Option<&str>,
        loader: Option<&str>,
        world: Option<&str>,
        existing: Option<&InstalledContent>,
    ) -> Result<Option<DownloadPlan>, String> {
        if project_id.is_empty() || !project_id.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err("Invalid Modrinth project ID.".to_string());
        }
        let project_url = format!("{API}/project/{project_id}");
        let project: Value = self.client.get(&project_url).send()
            .map_err(|error| format!("Could not load Modrinth project: {error}"))?
            .error_for_status().map_err(|error| error.to_string())?
            .json().map_err(|error| error.to_string())?;
        let slug = project.get("slug").and_then(Value::as_str).unwrap_or(project_id).to_string();
        let title = project.get("title").and_then(Value::as_str).unwrap_or(&slug).to_string();

        let versions_url = format!("{API}/project/{project_id}/version");
        let versions: Vec<Value> = self.client.get(&versions_url).send()
            .map_err(|error| format!("Could not load Modrinth versions: {error}"))?
            .error_for_status().map_err(|error| error.to_string())?
            .json().map_err(|error| error.to_string())?;
        let chosen = find_compatible_version(&versions, minecraft_version, loader, kind)
            .ok_or_else(|| "No Modrinth version matches the selected Minecraft version and loader.".to_string())?;
        let version_id = chosen.get("id").and_then(Value::as_str).ok_or("Version response has no ID.")?.to_string();
        let version_number = chosen.get("version_number").and_then(Value::as_str).unwrap_or("unknown").to_string();
        if existing.and_then(|record| record.version_id.as_deref()) == Some(version_id.as_str()) {
            return Ok(None);
        }
        let files = chosen.get("files").and_then(Value::as_array).ok_or("Version has no files.")?;
        let file = files.iter().find(|file| file.get("primary").and_then(Value::as_bool) == Some(true)).unwrap_or(&files[0]);
        let filename = file.get("filename").and_then(Value::as_str).ok_or("Version file has no filename.")?.to_string();
        if filename.is_empty() || filename == "." || filename == ".."
            || filename.contains('/') || filename.contains('\\')
            || Path::new(&filename).components().count() != 1
        {
            return Err("Modrinth returned an unsafe content filename.".to_string());
        }
        let lower_filename = filename.to_ascii_lowercase();
        match kind {
            ContentKind::Plugin if !lower_filename.ends_with(".jar") => {
                return Err("Modrinth returned a non-JAR file for a plugin install.".to_string());
            }
            ContentKind::Datapack if !lower_filename.ends_with(".zip") => {
                return Err("Modrinth returned a non-datapack archive for a datapack install.".to_string());
            }
            _ => {}
        }
        let game_versions = chosen.get("game_versions").and_then(Value::as_array)
            .map(|values| values.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default();
        let loaders = chosen.get("loaders").and_then(Value::as_array)
            .map(|values| values.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default();
        let dependencies = chosen.get("dependencies").and_then(Value::as_array)
            .map(|values| values.iter().filter_map(|value| value.get("project_id").and_then(Value::as_str).or_else(|| value.get("version_id").and_then(Value::as_str))).map(str::to_string).collect())
            .unwrap_or_default();
        let url = file.get("url").and_then(Value::as_str).ok_or("Version file has no URL.")?;
        let parsed = reqwest::Url::parse(url).map_err(|error| error.to_string())?;
        if parsed.scheme() != "https" || parsed.host_str() != Some("cdn.modrinth.com") {
            return Err("Refusing download: Modrinth file URL is not on the trusted HTTPS CDN.".to_string());
        }
        let expected_hash = file.get("hashes").and_then(|hashes| hashes.get("sha512"))
            .and_then(Value::as_str).ok_or("Modrinth did not provide a SHA-512 hash; refusing unverified download.")?.to_ascii_lowercase();
        let response = self.client.get(parsed).send()
            .map_err(|error| format!("Download failed: {error}"))?
            .error_for_status().map_err(|error| error.to_string())?;
        if response.content_length().is_some_and(|size| size > MAX_DOWNLOAD_BYTES as u64) {
            return Err("Download exceeds the 256 MiB safety limit.".to_string());
        }
        let bytes = response.bytes().map_err(|error| error.to_string())?.to_vec();
        if bytes.len() > MAX_DOWNLOAD_BYTES {
            return Err("Download exceeds the 256 MiB safety limit.".to_string());
        }
        let actual_hash = sha512_hex(&bytes);
        if actual_hash != expected_hash {
            return Err(format!("SHA-512 verification failed for {filename}; no files were changed."));
        }

        let (target, previous_target) = if let Some(record) = existing {
            // Updates may rename the file (plugins commonly include the
            // version in their filename). Install the new name in the same
            // directory and move the previous file into a backup.
            let old_target = safe_join(root, &record.install_path)?;
            let old_parent = old_target
                .parent()
                .ok_or("Installed content target has no parent directory.")?;
            let new_target = old_parent.join(&filename);
            let previous = (old_target != new_target).then_some(old_target);
            (new_target, previous)
        } else {
            let directory = if kind == ContentKind::Plugin {
                root.join(kind.install_dir())
            } else {
                let world_name = world.ok_or("Choose a world before installing a datapack.")?;
                if world_name.contains('/') || world_name.contains('\\') || world_name == "." || world_name == ".." {
                    return Err("Invalid world name.".to_string());
                }
                let world_dir = root.join(world_name);
                if !world_dir.join("level.dat").is_file() {
                    return Err("The selected datapack world does not exist or has no level.dat.".to_string());
                }
                world_dir.join(kind.install_dir())
            };
            (directory.join(&filename), None)
        };
        let parent = target.parent().ok_or("Install target has no parent directory.")?;
        fs::create_dir_all(parent).map_err(|error| format!("Could not create install directory: {error}"))?;
        if !parent.canonicalize().map_err(|error| error.to_string())?.starts_with(root) {
            return Err("Install path escapes the selected server directory.".to_string());
        }
        let record_id = match existing {
            Some(record) => record.id.clone(),
            None => match kind {
                ContentKind::Plugin => format!("modrinth:{project_id}"),
                ContentKind::Datapack => format!("modrinth:{project_id}:{}", world.unwrap_or("world")),
            },
        };
        Ok(Some(DownloadPlan {
            record_id,
            target,
            previous_target,
            filename,
            bytes,
            hash: actual_hash,
            new_version_id: version_id,
            new_version_number: version_number,
            project_id: project_id.to_string(),
            project_slug: slug,
            project_title: title,
            kind,
            game_versions,
            loaders,
            dependencies,
        }))
    }
}

/// Returns whether a version's Modrinth loader tags can be used on a server.
/// Paper and its forks accept legacy Spigot/Bukkit plugins; datapacks must be
/// tagged `datapack` so a mod JAR can never be placed in a world's folder.
fn loader_matches(kind: ContentKind, wanted: Option<&str>, loaders: &[&str]) -> bool {
    let loaders: Vec<String> = loaders.iter().map(|loader| loader.to_ascii_lowercase()).collect();
    let has_any = |names: &[&str]| names.iter().any(|name| loaders.iter().any(|loader| loader == name));
    if kind == ContentKind::Datapack {
        return has_any(&["datapack"]);
    }
    let Some(wanted) = wanted else {
        return has_any(&["paper", "spigot", "bukkit", "purpur", "folia"]);
    };
    match wanted.to_ascii_lowercase().as_str() {
        "paper" => has_any(&["paper", "spigot", "bukkit"]),
        "purpur" => has_any(&["purpur", "paper", "spigot", "bukkit"]),
        "spigot" => has_any(&["spigot", "bukkit"]),
        "bukkit" => has_any(&["bukkit"]),
        other => has_any(&[other]),
    }
}

/// Chooses the newest compatible stable Modrinth release. Alpha and beta
/// versions are ignored so users do not accidentally install prereleases.
fn find_compatible_version<'a>(
    versions: &'a [Value],
    minecraft_version: Option<&str>,
    loader: Option<&str>,
    kind: ContentKind,
) -> Option<&'a Value> {
    let compatible = |version: &Value| -> bool {
        let is_release = version
            .get("version_type")
            .and_then(Value::as_str)
            .is_some_and(|value| value.eq_ignore_ascii_case("release"));
        let game_ok = minecraft_version
            .map(|wanted| {
                version
                    .get("game_versions")
                    .and_then(Value::as_array)
                    .is_some_and(|values| values.iter().any(|value| value.as_str() == Some(wanted)))
            })
            .unwrap_or(true);
        let loaders: Vec<&str> = version
            .get("loaders")
            .and_then(Value::as_array)
            .map(|values| values.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let loader_ok = loader_matches(kind, loader, &loaders);
        let files_ok = version
            .get("files")
            .and_then(Value::as_array)
            .is_some_and(|files| !files.is_empty());
        is_release && game_ok && loader_ok && files_ok
    };
    versions.iter().find(|version| compatible(version))
}

fn apply_batch(root: &Path, plans: Vec<DownloadPlan>) -> Result<(), String> {
    if plans.is_empty() { return Err("There are no files to install.".to_string()); }
    let mut targets = std::collections::HashSet::new();
    for plan in &plans {
        if !targets.insert(plan.target.clone()) {
            return Err("The batch contains multiple updates targeting the same file.".to_string());
        }
        if plan.target.exists() && !plan.target.is_file() {
            return Err(format!("Install target is not a regular file: {}", plan.target.display()));
        }
    }

    let transaction = root.join(".bloodmc").join(format!("staging-{}", now_nanos()));
    fs::create_dir_all(&transaction).map_err(|error| error.to_string())?;
    let mut staged = Vec::new();
    for (index, plan) in plans.iter().enumerate() {
        let staged_path = transaction.join(format!("{index}.download"));
        let mut file = fs::File::create(&staged_path).map_err(|error| error.to_string())?;
        file.write_all(&plan.bytes).map_err(|error| error.to_string())?;
        file.sync_all().map_err(|error| error.to_string())?;
        let verified = sha512_hex(&fs::read(&staged_path).map_err(|error| error.to_string())?);
        if verified != plan.hash {
            let _ = fs::remove_dir_all(&transaction);
            return Err("Staged file hash verification failed; transaction cancelled.".to_string());
        }
        staged.push(staged_path);
    }

    let mut registry = load_registry(root)?;
    let mut backups: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    let mut committed = Vec::new();
    let backup_existing = |source: &Path,
                           backups: &mut Vec<(PathBuf, Option<PathBuf>)>|
     -> Result<(), String> {
        if !source.exists() {
            return Ok(());
        }
        let backup = unique_backup_path(source);
        fs::rename(source, &backup).map_err(|error| {
            format!("Could not move {} into its backup: {error}", source.display())
        })?;
        backups.push((source.to_path_buf(), Some(backup)));
        Ok(())
    };
    for (index, plan) in plans.iter().enumerate() {
        if let Err(error) = backup_existing(&plan.target, &mut backups) {
            rollback_files(&committed, &backups);
            let _ = fs::remove_dir_all(&transaction);
            return Err(error);
        }
        if let Some(previous) = plan.previous_target.as_ref() {
            if previous != &plan.target {
                if let Err(error) = backup_existing(previous, &mut backups) {
                    rollback_files(&committed, &backups);
                    let _ = fs::remove_dir_all(&transaction);
                    return Err(error);
                }
            }
        }
        if let Err(error) = fs::rename(&staged[index], &plan.target) {
            rollback_files(&committed, &backups);
            let _ = fs::remove_dir_all(&transaction);
            return Err(format!("Could not replace {}: {error}", plan.target.display()));
        }
        committed.push(plan.target.clone());
        let relative = relative_string(root, &plan.target)?;
        let record = InstalledContent {
            id: plan.record_id.clone(),
            project_id: Some(plan.project_id.clone()),
            project_slug: Some(plan.project_slug.clone()),
            project_title: plan.project_title.clone(),
            kind: plan.kind,
            version_id: Some(plan.new_version_id.clone()),
            version_number: Some(plan.new_version_number.clone()),
            filename: plan.filename.clone(),
            install_path: relative,
            sha512: Some(plan.hash.clone()),
            game_versions: plan.game_versions.clone(),
            loaders: plan.loaders.clone(),
            dependencies: plan.dependencies.clone(),
            installed_at: now(),
            managed: true,
            update_available: false,
        };
        if let Some(existing) = registry.iter_mut().find(|entry| entry.id == plan.record_id) {
            *existing = record;
        } else {
            registry.push(record);
        }
    }

    if let Err(error) = save_registry(root, &registry) {
        rollback_files(&committed, &backups);
        let _ = fs::remove_dir_all(&transaction);
        return Err(format!("Could not save managed-content registry; installed files were rolled back: {error}"));
    }
    let _ = fs::remove_dir_all(&transaction);
    // Keep backup files after success so the user can manually restore previous versions.
    Ok(())
}

fn rollback_files(committed: &[PathBuf], backups: &[(PathBuf, Option<PathBuf>)]) {
    for target in committed.iter().rev() {
        if let Some((_, Some(backup))) = backups.iter().find(|(path, _)| path == target) {
            // Copying over the destination also works on Windows, where rename
            // cannot replace an existing file.
            let _ = fs::copy(backup, target);
        } else {
            let _ = fs::remove_file(target);
        }
    }
    // Restore files that were moved aside but never replaced (for example the
    // previous filename of a renamed plugin update).
    for (original, backup) in backups {
        if let Some(backup) = backup {
            if !committed.iter().any(|path| path == original) && !original.exists() {
                let _ = fs::copy(backup, original);
            }
        }
    }
}

fn unique_backup_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "content".to_string());
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let stamp = now_nanos();
    let mut counter = 0_u32;
    loop {
        let candidate = parent.join(format!(
            "{file_name}.bloodmc-backup-{stamp}-{counter}"
        ));
        if !candidate.exists() {
            return candidate;
        }
        counter = counter.saturating_add(1);
    }
}

fn load_registry(root: &Path) -> Result<Vec<InstalledContent>, String> {
    let path = registry_path(root);
    if !path.exists() { return Ok(Vec::new()); }
    let text = fs::read_to_string(path).map_err(|error| format!("Could not read managed-content registry: {error}"))?;
    let value: Value = serde_json::from_str(&text).map_err(|error| format!("Managed-content registry is invalid JSON: {error}"))?;
    let entries = value.get("items").and_then(Value::as_array).ok_or("Managed-content registry has no items array.")?;
    entries.iter().map(parse_record).collect()
}

fn save_registry(root: &Path, records: &[InstalledContent]) -> Result<(), String> {
    let directory = root.join(".bloodmc");
    fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let path = registry_path(root);
    let temp = directory.join("managed-content.json.tmp");
    let items: Vec<Value> = records.iter().map(|record| json!({
        "id": record.id,
        "project_id": record.project_id,
        "project_slug": record.project_slug,
        "project_title": record.project_title,
        "kind": record.kind.as_str(),
        "version_id": record.version_id,
        "version_number": record.version_number,
        "filename": record.filename,
        "install_path": record.install_path,
        "sha512": record.sha512,
        "game_versions": record.game_versions,
        "loaders": record.loaders,
        "dependencies": record.dependencies,
        "installed_at": record.installed_at,
        "managed": record.managed
    })).collect();
    let data = serde_json::to_vec_pretty(&json!({"schema_version": 1, "items": items}))
        .map_err(|error| error.to_string())?;
    let mut file = fs::File::create(&temp).map_err(|error| error.to_string())?;
    file.write_all(&data).map_err(|error| error.to_string())?;
    file.sync_all().map_err(|error| error.to_string())?;
    drop(file);
    // `fs::rename` replaces an existing destination on both Unix and Windows
    // (MoveFileEx with MOVEFILE_REPLACE_EXISTING), so the previous registry is
    // never moved away before the new file is ready.
    if let Err(error) = fs::rename(&temp, &path) {
        let _ = fs::remove_file(&temp);
        return Err(format!("Could not atomically save registry: {error}"));
    }
    Ok(())
}

fn parse_record(value: &Value) -> Result<InstalledContent, String> {
    let string = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_string);
    let kind = match string("kind").as_deref() {
        Some("plugin") => ContentKind::Plugin,
        Some("datapack") => ContentKind::Datapack,
        _ => return Err("Managed-content registry contains an unknown content type.".to_string()),
    };
    Ok(InstalledContent {
        id: string("id").ok_or("Registry item is missing id.")?,
        project_id: string("project_id"),
        project_slug: string("project_slug"),
        project_title: string("project_title").unwrap_or_else(|| "Unknown".to_string()),
        kind,
        version_id: string("version_id"),
        version_number: string("version_number"),
        filename: string("filename").ok_or("Registry item is missing filename.")?,
        install_path: string("install_path").ok_or("Registry item is missing install_path.")?,
        sha512: string("sha512"),
        game_versions: value.get("game_versions").and_then(Value::as_array).map(|values| values.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default(),
        loaders: value.get("loaders").and_then(Value::as_array).map(|values| values.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default(),
        dependencies: value.get("dependencies").and_then(Value::as_array).map(|values| values.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default(),
        installed_at: value.get("installed_at").and_then(Value::as_u64).unwrap_or(0),
        managed: value.get("managed").and_then(Value::as_bool).unwrap_or(false),
        update_available: false,
    })
}


fn read_plugin_metadata(path: &Path) -> (Option<String>, Option<String>) {
    let file = match fs::File::open(path) { Ok(file) => file, Err(_) => return (None, None) };
    let mut archive = match ZipArchive::new(file) { Ok(archive) => archive, Err(_) => return (None, None) };
    let metadata_name = if archive.file_names().any(|name| name.as_deref().ok() == Some("paper-plugin.yml")) {
        "paper-plugin.yml"
    } else if archive.file_names().any(|name| name.as_deref().ok() == Some("plugin.yml")) {
        "plugin.yml"
    } else {
        return (None, None);
    };
    let mut content = String::new();
    let read_result = match archive.by_name(metadata_name) {
        Ok(mut metadata_file) => metadata_file.read_to_string(&mut content),
        Err(_) => return (None, None),
    };
    if read_result.is_err() { return (None, None); }
    let field = |key: &str| content.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        if name.trim() != key { return None; }
        Some(value.trim().trim_matches('"').trim_matches('\'').to_string())
    });
    (field("name").filter(|value| !value.is_empty()), field("version").filter(|value| !value.is_empty()))
}

fn read_datapack_metadata(path: &Path) -> (Option<String>, Option<u64>) {
    let text = if path.is_dir() {
        fs::read_to_string(path.join("pack.mcmeta")).ok()
    } else {
        let file = fs::File::open(path).ok();
        file.and_then(|file| {
            let mut archive = ZipArchive::new(file).ok()?;
            let mut metadata = archive.by_name("pack.mcmeta").ok()?;
            let mut text = String::new();
            metadata.read_to_string(&mut text).ok()?;
            Some(text)
        })
    };
    let Some(text) = text else { return (None, None) };
    let Ok(value) = serde_json::from_str::<Value>(&text) else { return (None, None) };
    let pack = value.get("pack");
    let description = pack.and_then(|pack| pack.get("description")).and_then(|description| {
        description.as_str().map(str::to_string).or_else(|| {
            description.as_array().map(|parts| parts.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(""))
        })
    }).filter(|value| !value.is_empty());
    let format = pack.and_then(|pack| pack.get("pack_format")).and_then(Value::as_u64);
    (description, format)
}

fn registry_path(root: &Path) -> PathBuf { root.join(".bloodmc").join("managed-content.json") }
fn sha512_hex(bytes: &[u8]) -> String {
    let digest = Sha512::digest(bytes);
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest { let _ = write!(&mut output, "{byte:02x}"); }
    output
}

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() }
fn now_nanos() -> u128 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() }
fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension().is_some_and(|value| value.eq_ignore_ascii_case(extension))
}
fn relative_string(root: &Path, path: &Path) -> Result<String, String> {
    let relative = path.strip_prefix(root).map_err(|_| "Content path is outside the server directory.")?;
    Ok(relative.to_string_lossy().replace('\\', "/"))
}
fn safe_join(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let path = Path::new(relative);
    if path.components().any(|component| !matches!(component, Component::Normal(_))) {
        return Err("Registry contains an unsafe install path.".to_string());
    }
    let joined = root.join(path);
    if !joined.starts_with(root) { return Err("Registry path escapes server directory.".to_string()); }
    Ok(joined)
}
fn discover_worlds(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut worlds = Vec::new();
    for entry in fs::read_dir(root).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        if entry.path().is_dir() && entry.path().join("level.dat").is_file() {
            worlds.push(entry.path());
        }
    }
    Ok(worlds)
}
fn world_from_path(path: &str) -> Option<&str> {
    let mut parts = path.split('/');
    let first = parts.next()?;
    let second = parts.next()?;
    (second == "datapacks").then_some(first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::{fs, time::{SystemTime, UNIX_EPOCH}};

    fn temp_dir() -> PathBuf {
        let id = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("bloodmc-content-{id}"));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn registry_round_trips_managed_records() {
        let root = temp_dir();
        let record = InstalledContent {
            id: "modrinth:abc123".into(),
            project_id: Some("abc123".into()),
            project_slug: Some("example".into()),
            project_title: "Example".into(),
            kind: ContentKind::Plugin,
            version_id: Some("version1".into()),
            version_number: Some("1.0.0".into()),
            filename: "Example.jar".into(),
            install_path: "plugins/Example.jar".into(),
            sha512: Some("deadbeef".into()),
            game_versions: vec!["1.21.4".into()],
            loaders: vec!["paper".into()],
            dependencies: vec!["dep123".into()],
            installed_at: 123,
            managed: true,
            update_available: false,
        };
        save_registry(&root, &[record.clone()]).unwrap();
        let loaded = load_registry(&root).unwrap();
        assert_eq!(loaded, vec![record]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn inventory_finds_unmanaged_plugins_and_datapacks() {
        let root = temp_dir();
        fs::create_dir_all(root.join("plugins")).unwrap();
        fs::write(root.join("plugins/Other.jar"), b"jar").unwrap();
        fs::create_dir_all(root.join("world/datapacks")).unwrap();
        fs::write(root.join("world/level.dat"), b"world").unwrap();
        fs::write(root.join("world/datapacks/Pack.zip"), b"zip").unwrap();
        let manager = ContentManager::new().unwrap();
        let entries = manager.inventory(&root).unwrap();
        assert_eq!(entries.len(), 2);
        assert!(entries.iter().any(|entry| entry.kind == ContentKind::Plugin && !entry.managed));
        assert!(entries.iter().any(|entry| entry.kind == ContentKind::Datapack && !entry.managed));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_paths_that_escape_server_root() {
        let root = temp_dir();
        assert!(safe_join(&root, "../outside.jar").is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn inventory_skips_managed_records_whose_file_is_gone() {
        let root = temp_dir();
        let record = InstalledContent {
            id: "modrinth:gone".into(),
            project_id: Some("gone".into()),
            project_slug: Some("gone".into()),
            project_title: "Gone".into(),
            kind: ContentKind::Plugin,
            version_id: Some("v1".into()),
            version_number: Some("1.0".into()),
            filename: "Gone.jar".into(),
            install_path: "plugins/Gone.jar".into(),
            sha512: Some("deadbeef".into()),
            game_versions: vec![],
            loaders: vec![],
            dependencies: vec![],
            installed_at: 1,
            managed: true,
            update_available: false,
        };
        save_registry(&root, &[record]).unwrap();
        let manager = ContentManager::new().unwrap();
        let entries = manager.inventory(&root).unwrap();
        assert!(entries.is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn compatible_version_prefers_stable_release() {
        let versions = vec![
            json!({
                "id": "beta1",
                "version_type": "beta",
                "game_versions": ["1.21.4"],
                "loaders": ["paper"],
                "files": [{"primary": true}]
            }),
            json!({
                "id": "old-release",
                "version_type": "release",
                "game_versions": ["1.20.6"],
                "loaders": ["paper"],
                "files": [{"primary": true}]
            }),
            json!({
                "id": "new-release",
                "version_type": "release",
                "game_versions": ["1.21.4"],
                "loaders": ["paper"],
                "files": [{"primary": true}]
            }),
        ];
        let chosen = find_compatible_version(&versions, Some("1.21.4"), Some("paper"), ContentKind::Plugin)
            .and_then(|version| version.get("id"))
            .and_then(Value::as_str);
        assert_eq!(chosen, Some("new-release"));
        let beta_only = &versions[..1];
        let chosen_beta = find_compatible_version(beta_only, Some("1.21.4"), Some("paper"), ContentKind::Plugin)
            .and_then(|version| version.get("id"))
            .and_then(Value::as_str);
        assert_eq!(chosen_beta, None);
    }

    #[test]
    fn paper_accepts_spigot_and_bukkit_plugins() {
        let versions = vec![
            json!({
                "id": "paper-only",
                "version_type": "release",
                "game_versions": ["1.21.4"],
                "loaders": ["paper"],
                "files": [{"primary": true}]
            }),
            json!({
                "id": "spigot-only",
                "version_type": "release",
                "game_versions": ["1.21.4"],
                "loaders": ["spigot"],
                "files": [{"primary": true}]
            }),
            json!({
                "id": "bukkit-only",
                "version_type": "release",
                "game_versions": ["1.21.4"],
                "loaders": ["bukkit"],
                "files": [{"primary": true}]
            }),
        ];
        let chosen = find_compatible_version(&versions[1..], Some("1.21.4"), Some("paper"), ContentKind::Plugin)
            .and_then(|version| version.get("id"))
            .and_then(Value::as_str);
        assert_eq!(chosen, Some("spigot-only"));
        let chosen = find_compatible_version(&versions[2..], Some("1.21.4"), Some("paper"), ContentKind::Plugin)
            .and_then(|version| version.get("id"))
            .and_then(Value::as_str);
        assert_eq!(chosen, Some("bukkit-only"));
    }

    #[test]
    fn renamed_update_backs_up_previous_file_and_replaces_registry_path() {
        let root = temp_dir();
        fs::create_dir_all(root.join("plugins")).unwrap();
        fs::write(root.join("plugins/Old-1.0.jar"), b"old").unwrap();
        let record = InstalledContent {
            id: "modrinth:abc".into(),
            project_id: Some("abc".into()),
            project_slug: Some("example".into()),
            project_title: "Example".into(),
            kind: ContentKind::Plugin,
            version_id: Some("v1".into()),
            version_number: Some("1.0".into()),
            filename: "Old-1.0.jar".into(),
            install_path: "plugins/Old-1.0.jar".into(),
            sha512: Some(sha512_hex(b"old")),
            game_versions: vec![],
            loaders: vec![],
            dependencies: vec![],
            installed_at: 1,
            managed: true,
            update_available: false,
        };
        save_registry(&root, &[record]).unwrap();
        let bytes = b"new-plugin-bytes".to_vec();
        let hash = sha512_hex(&bytes);
        let plan = DownloadPlan {
            record_id: "modrinth:abc".into(),
            target: root.join("plugins/New-2.0.jar"),
            previous_target: Some(root.join("plugins/Old-1.0.jar")),
            filename: "New-2.0.jar".into(),
            bytes,
            hash,
            new_version_id: "v2".into(),
            new_version_number: "2.0".into(),
            project_id: "abc".into(),
            project_slug: "example".into(),
            project_title: "Example".into(),
            kind: ContentKind::Plugin,
            game_versions: vec![],
            loaders: vec![],
            dependencies: vec![],
        };
        apply_batch(&root, vec![plan]).unwrap();
        assert!(!root.join("plugins/Old-1.0.jar").exists());
        assert_eq!(fs::read(root.join("plugins/New-2.0.jar")).unwrap(), b"new-plugin-bytes");
        let backups: Vec<_> = fs::read_dir(root.join("plugins"))
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| {
                let name = entry.file_name().to_string_lossy().to_string();
                name.starts_with("Old-1.0.jar.bloodmc-backup-")
            })
            .collect();
        assert_eq!(backups.len(), 1);
        let records = load_registry(&root).unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].install_path, "plugins/New-2.0.jar");
        assert_eq!(records[0].filename, "New-2.0.jar");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn datapacks_require_datapack_loader() {
        let versions = vec![
            json!({
                "id": "mod-jar",
                "version_type": "release",
                "game_versions": ["1.21.4"],
                "loaders": ["fabric"],
                "files": [{"primary": true}]
            }),
            json!({
                "id": "datapack",
                "version_type": "release",
                "game_versions": ["1.21.4"],
                "loaders": ["datapack"],
                "files": [{"primary": true}]
            }),
        ];
        let chosen = find_compatible_version(&versions, Some("1.21.4"), Some("paper"), ContentKind::Datapack)
            .and_then(|version| version.get("id"))
            .and_then(Value::as_str);
        assert_eq!(chosen, Some("datapack"));
        let rejected = find_compatible_version(&versions[..1], Some("1.21.4"), Some("paper"), ContentKind::Datapack);
        assert!(rejected.is_none());
    }
}

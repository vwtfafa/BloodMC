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
        let plan = self.resolve_download(&root, project_id, kind, minecraft_version, loader, world, None)?;
        apply_batch(&root, vec![plan])?;
        let records = load_registry(&root)?;
        records.into_iter().find(|record| record.project_id.as_deref() == Some(project_id))
            .ok_or_else(|| "Installed content was written, but its registry entry could not be reloaded.".to_string())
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
            if let Some(latest) = versions.iter().find(|version| {
                let game_ok = minecraft_version.map(|wanted| {
                    version.get("game_versions").and_then(Value::as_array)
                        .is_some_and(|values| values.iter().any(|value| value.as_str() == Some(wanted)))
                }).unwrap_or(true);
                let loader_ok = if record.kind == ContentKind::Datapack { true } else {
                    loader.map(|wanted| {
                        version.get("loaders").and_then(Value::as_array)
                            .is_some_and(|values| values.iter().any(|value| value.as_str().is_some_and(|value| value.eq_ignore_ascii_case(wanted))))
                    }).unwrap_or(true)
                };
                game_ok && loader_ok && version.get("files").and_then(Value::as_array).is_some_and(|files| !files.is_empty())
            }) {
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
                Ok(plan) => {
                    total_download_bytes = total_download_bytes.saturating_add(plan.bytes.len());
                    if total_download_bytes > 1024 * 1024 * 1024 {
                        return Err("The selected batch exceeds the 1 GiB download safety limit.".to_string());
                    }
                    plans.push(plan);
                },
                Err(error) if error.contains("is already up to date") => {}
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
    ) -> Result<DownloadPlan, String> {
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
        let chosen = versions.iter().find(|version| {
            let game_ok = minecraft_version.map(|wanted| {
                version.get("game_versions").and_then(Value::as_array)
                    .is_some_and(|values| values.iter().any(|value| value.as_str() == Some(wanted)))
            }).unwrap_or(true);
            let loader_ok = if kind == ContentKind::Datapack { true } else {
                loader.map(|wanted| {
                    version.get("loaders").and_then(Value::as_array)
                        .is_some_and(|values| values.iter().any(|value| value.as_str().is_some_and(|v| v.eq_ignore_ascii_case(wanted))))
                }).unwrap_or(true)
            };
            let kind_ok = version.get("files").and_then(Value::as_array).is_some_and(|files| !files.is_empty());
            game_ok && loader_ok && kind_ok
        }).ok_or_else(|| "No Modrinth version matches the selected Minecraft version and loader.".to_string())?;
        let version_id = chosen.get("id").and_then(Value::as_str).ok_or("Version response has no ID.")?.to_string();
        let version_number = chosen.get("version_number").and_then(Value::as_str).unwrap_or("unknown").to_string();
        if existing.and_then(|record| record.version_id.as_deref()) == Some(version_id.as_str()) {
            return Err(format!("'{}' is already up to date.", title));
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

        let target = if let Some(record) = existing {
            if filename != record.filename {
                return Err(format!("The upstream filename for '{}' changed; refusing an ambiguous in-place update.", title));
            }
            safe_join(root, &record.install_path)?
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
            directory.join(&filename)
        };
        let parent = target.parent().ok_or("Install target has no parent directory.")?;
        fs::create_dir_all(parent).map_err(|error| format!("Could not create install directory: {error}"))?;
        if !parent.canonicalize().map_err(|error| error.to_string())?.starts_with(root) {
            return Err("Install path escapes the selected server directory.".to_string());
        }
        Ok(DownloadPlan {
            record_id: existing.map(|record| record.id.clone()).unwrap_or_else(|| format!("modrinth:{project_id}")),
            target,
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
        })
    }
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
    for (index, plan) in plans.iter().enumerate() {
        let backup = if plan.target.exists() {
            let backup = plan.target.with_file_name(format!(
                "{}.bloodmc-backup-{}", plan.target.file_name().unwrap_or_default().to_string_lossy(), now_nanos()
            ));
            if let Err(error) = fs::rename(&plan.target, &backup) {
                rollback_files(&committed, &backups);
                let _ = fs::remove_dir_all(&transaction);
                return Err(format!("Could not move the old file into its backup: {error}"));
            }
            Some(backup)
        } else { None };
        backups.push((plan.target.clone(), backup));
        committed.push(plan.target.clone());
        if let Err(error) = fs::rename(&staged[index], &plan.target) {
            rollback_files(&committed, &backups);
            let _ = fs::remove_dir_all(&transaction);
            return Err(format!("Could not replace {}: {error}", plan.target.display()));
        }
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
    let old = directory.join("managed-content.json.previous");
    if old.exists() {
        fs::remove_file(&old).map_err(|error| format!("Could not clear previous registry snapshot: {error}"))?;
    }
    let had_previous = path.exists();
    if had_previous {
        fs::rename(&path, &old).map_err(|error| format!("Could not stage previous registry: {error}"))?;
    }
    if let Err(error) = fs::rename(&temp, &path) {
        if had_previous { let _ = fs::rename(&old, &path); }
        return Err(format!("Could not atomically save registry: {error}"));
    }
    if had_previous { let _ = fs::remove_file(old); }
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
}

mod ipc;
mod paper_api;
mod server_metadata;
mod content_manager;
mod updater;

use paper_api::{PaperApi, PaperBuild};
use server_metadata::{ServerMetadata, ServerMetadataScanner};
use content_manager::{ContentKind, ContentManager, InstalledContent, ModrinthProject};
use updater::{AppUpdater, UpdateInfo};

use gpui::prelude::FluentBuilder;
use gpui::{
    App, AppContext, Bounds, Context, InteractiveElement, IntoElement, ParentElement, QuitMode,
    Keystroke, Render, StatefulInteractiveElement, Styled, TaskExt, Window, WindowBounds, WindowOptions, div,
    px, rgb, size,
};
use gpui_platform::application;
use ipc::{BackendClient, ServerProfile};

#[derive(Clone, Copy, PartialEq, Eq)]
enum InputTarget {
    None,
    Name,
    Directory,
    ContentQuery,
    ContentWorld,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Dashboard,
    Servers,
    Plugins,
    Console,
    Backups,
    Settings,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Dashboard => "Home",
            Self::Servers => "Servers",
            Self::Plugins => "Plugins",
            Self::Console => "Console",
            Self::Backups => "Backups",
            Self::Settings => "Settings",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Dashboard => "Your servers and Minecraft setup at a glance.",
            Self::Servers => "Register and manage local Paper server profiles.",
            Self::Plugins => "Discover plugins and datapacks, and manage what is installed on your servers.",
            Self::Console => "Live process output will arrive with Minecraft Core.",
            Self::Backups => "Backup management is planned for BMC-006.",
            Self::Settings => "Application and backend configuration.",
        }
    }
}

struct BloodMcApp {
    page: Page,
    backend: Option<BackendClient>,
    connection: String,
    detail: String,
    server_count: usize,
    server_profiles: Vec<ServerProfile>,
    server_name_input: String,
    server_directory_input: String,
    active_input: InputTarget,
    paper_versions: Vec<String>,
    paper_builds: Vec<PaperBuild>,
    paper_selected_version: Option<String>,
    paper_selected_build: Option<u64>,
    created_server_directory: Option<String>,
    paper_loading: bool,
    paper_message: String,
    metadata_scanner: ServerMetadataScanner,
    detected_metadata: Option<ServerMetadata>,
    loading_frame: usize,
    update_confirmed_stopped: bool,
    content_query: String,
    content_world: String,
    content_kind: ContentKind,
    content_server_directory: String,
    content_results: Vec<ModrinthProject>,
    installed_content: Vec<InstalledContent>,
    selected_content_ids: Vec<String>,
    content_message: String,
    content_loading: bool,
    content_server_stopped_confirmed: bool,
    update_loading: bool,
    update_message: String,
    update_info: Option<UpdateInfo>,
}

impl BloodMcApp {
    fn new() -> Self {
        match BackendClient::spawn() {
            Ok(mut backend) => match backend.health() {
                Ok(status) => {
                    let ready_event_received = backend
                        .poll_events()
                        .map(|events| events.iter().any(|event| event.event == "system.ready"))
                        .unwrap_or(false);
                    let (server_profiles, detail) = match backend.servers() {
                        Ok(profiles) => (
                            profiles,
                            if ready_event_received {
                                "Blood backend ready event received; server registry loaded.".to_string()
                            } else {
                                "Blood backend connected and server registry loaded.".to_string()
                            },
                        ),
                        Err(error) => (Vec::new(), error),
                    };
                    let server_count = server_profiles.len();
                    let default_content_server_directory = server_profiles.first().map(|profile| profile.directory.clone()).unwrap_or_default();
                    Self {
                        page: Page::Dashboard,
                        backend: Some(backend),
                        connection: format!("Connected · {status}"),
                        detail,
                        server_count,
                        server_profiles,
                        server_name_input: String::new(),
                        server_directory_input: String::new(),
                        active_input: InputTarget::None,
                        paper_versions: Vec::new(),

                        paper_builds: Vec::new(),

                        paper_selected_version: None,
                        paper_selected_build: None,
                        created_server_directory: None,
                        paper_loading: false,
                        paper_message: String::new(),
                    metadata_scanner: ServerMetadataScanner::default(),
                    detected_metadata: None,
                    loading_frame: 0,
                    update_confirmed_stopped: false,
                    content_query: String::new(),
                    content_world: "world".to_string(),
                    content_kind: ContentKind::Plugin,
                    content_server_directory: default_content_server_directory,
                    content_results: Vec::new(),
                    installed_content: Vec::new(),
                    selected_content_ids: Vec::new(),
                    content_message: "Select a server, then scan its installed content.".to_string(),
                    content_loading: false,
                    content_server_stopped_confirmed: false,
                    update_loading: false,
                    update_message: "Check GitHub for the newest BloodMC build.".to_string(),
                    update_info: None,
                    }
                },
                Err(error) => Self {
                    page: Page::Dashboard,
                    backend: None,
                    connection: "Backend unavailable".to_string(),
                    detail: error,
                    server_count: 0,
                    server_profiles: Vec::new(),
                    server_name_input: String::new(),
                    server_directory_input: String::new(),
                    active_input: InputTarget::None,
                    paper_versions: Vec::new(),

                    paper_builds: Vec::new(),

                    paper_selected_version: None,
                    paper_selected_build: None,
                    created_server_directory: None,
                    paper_loading: false,
                    paper_message: String::new(),
                    metadata_scanner: ServerMetadataScanner::default(),
                    detected_metadata: None,
                    loading_frame: 0,
                    update_confirmed_stopped: false,
                    content_query: String::new(),
                    content_world: "world".to_string(),
                    content_kind: ContentKind::Plugin,
                    content_server_directory: String::new(),
                    content_results: Vec::new(),
                    installed_content: Vec::new(),
                    selected_content_ids: Vec::new(),
                    content_message: "Select a server, then scan its installed content.".to_string(),
                    content_loading: false,
                    content_server_stopped_confirmed: false,
                    update_loading: false,
                    update_message: "Check GitHub for the newest BloodMC build.".to_string(),
                    update_info: None,
                },
            },
            Err(error) => Self {
                page: Page::Dashboard,
                backend: None,
                connection: "Backend offline".to_string(),
                detail: error,
                server_count: 0,
                server_profiles: Vec::new(),
                server_name_input: String::new(),
                server_directory_input: String::new(),
                active_input: InputTarget::None,
                paper_versions: Vec::new(),

                paper_builds: Vec::new(),

                paper_selected_version: None,
                paper_selected_build: None,
                created_server_directory: None,
                paper_loading: false,
                paper_message: String::new(),
                metadata_scanner: ServerMetadataScanner::default(),
                detected_metadata: None,
                loading_frame: 0,
                update_confirmed_stopped: false,
                content_query: String::new(),
                content_world: "world".to_string(),
                content_kind: ContentKind::Plugin,
                content_server_directory: String::new(),
                content_results: Vec::new(),
                installed_content: Vec::new(),
                selected_content_ids: Vec::new(),
                content_message: "Select a server, then scan its installed content.".to_string(),
                content_loading: false,
                content_server_stopped_confirmed: false,
                update_loading: false,
                update_message: "Check GitHub for the newest BloodMC build.".to_string(),
                update_info: None,
            },
        }
    }


    fn check_app_updates(&mut self, cx: &mut Context<Self>) {
        if self.update_loading { return; }
        self.update_loading = true;
        self.update_message = "Checking the latest GitHub build and its checksum...".to_string();
        self.update_info = None;
        cx.notify();

        let task = cx.background_spawn(async move {
            AppUpdater::new()?.check_latest()
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.update_loading = false;
                match result {
                    Ok(Some(update)) => {
                        app.update_message = format!(
                            "Build {} is available · commit {}",
                            update.tag,
                            &update.commit[..update.commit.len().min(12)]
                        );
                        app.update_info = Some(update);
                    }
                    Ok(None) => {
                        app.update_message = format!(
                            "BloodMC is up to date · {}",
                            AppUpdater::current_commit()
                        );
                    }
                    Err(error) => app.update_message = format!("Update check failed: {error}"),
                }
                cx.notify();
            });
        }).detach();
    }

    fn install_app_update(&mut self, cx: &mut Context<Self>) {
        if self.update_loading { return; }
        let Some(update) = self.update_info.clone() else {
            self.update_message = "Check for updates first.".to_string();
            cx.notify();
            return;
        };
        self.update_loading = true;
        self.update_message = "Downloading and verifying BloodMC.exe...".to_string();
        cx.notify();

        let task = cx.background_spawn(async move {
            let updater = AppUpdater::new()?;
            updater.download_and_launch(&update)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.update_loading = false;
                match result {
                    Ok(()) => {
                        app.update_message = "Verified update staged. Restarting BloodMC...".to_string();
                        cx.notify();
                        std::process::exit(0);
                    }
                    Err(error) => {
                        app.update_message = format!("Update failed safely: {error}");
                        cx.notify();
                    }
                }
            });
        }).detach();
    }

    fn refresh_servers(&mut self) {
        match self.backend.as_mut() {
            Some(backend) => match backend.servers() {
                Ok(profiles) => {
                    self.server_count = profiles.len();
                    self.server_profiles = profiles;
                    self.detail = "Server registry refreshed successfully.".to_string();
                }
                Err(error) => self.detail = error,
            },
            None => {
                self.detail = "Backend is offline. Build it with blood build bloodmc_backend.main -o target/bloodmc-backend.exe.".to_string();
            }
        }
    }

    fn start_loading_animation(&mut self, _cx: &mut Context<Self>) {
        // Keep a stable loading indicator without spawning a UI-thread timer.
        self.loading_frame = 0;
    }

    fn load_paper_versions(&mut self, cx: &mut Context<Self>) {
        if self.paper_loading {
            return;
        }
        self.paper_loading = true;
        self.start_loading_animation(cx);
        self.paper_message = "Loading Paper versions from the official API...".to_string();
        cx.notify();

        let task = cx.background_spawn(async move {
            let api = PaperApi::new()?;
            api.versions()
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.paper_loading = false;
                match result {
                    Ok(versions) => {
                        app.paper_message = format!("Loaded {} Paper versions.", versions.len());
                        app.paper_versions = versions;
                    }
                    Err(error) => {
                        app.paper_message = format!("Paper API error: {error}");
                    }
                }
                cx.notify();
            });
        }).detach();
    }

    fn load_paper_builds(&mut self, version: String, cx: &mut Context<Self>) {
        if self.paper_loading {
            return;
        }
        self.paper_selected_version = Some(version.clone());
        self.paper_selected_build = None;
        self.paper_builds.clear();
        self.paper_loading = true;
        self.start_loading_animation(cx);
        self.paper_message = format!("Loading Paper builds for {version}...");
        cx.notify();

        let task = cx.background_spawn(async move {
            let api = PaperApi::new()?;
            api.builds(&version)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.paper_loading = false;
                match result {
                    Ok(builds) => {
                        app.paper_message = format!(
                            "Loaded {} builds for {}.",
                            builds.len(),
                            app.paper_selected_version.as_deref().unwrap_or("Paper")
                        );
                        app.paper_builds = builds;
                    }
                    Err(error) => app.paper_message = format!("Paper API error: {error}"),
                }
                cx.notify();
            });
        }).detach();
    }

    fn create_paper_server(&mut self, cx: &mut Context<Self>) {
        if self.paper_loading {
            return;
        }
        let name = self.server_name_input.trim().to_owned();
        let directory = self.server_directory_input.trim().to_owned();
        let Some(version) = self.paper_selected_version.clone() else {
            self.paper_message = "Select a Minecraft version first.".to_string();
            cx.notify();
            return;
        };
        let Some(build_id) = self.paper_selected_build else {
            self.paper_message = "Select a Paper build first.".to_string();
            cx.notify();
            return;
        };
        if name.is_empty() || directory.is_empty() {
            self.paper_message = "Enter a server name and an empty target directory.".to_string();
            cx.notify();
            return;
        }

        self.paper_loading = true;
        self.paper_message = format!("Downloading and verifying Paper {version} build {build_id}...");
        cx.notify();
        let target_directory = directory.clone();
        let task_version = version.clone();
        let task = cx.background_spawn(async move {
            let api = PaperApi::new()?;
            api.create_server_files(&task_version, build_id, std::path::Path::new(&target_directory))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.paper_loading = false;
                match result {
                    Ok(build) => {
                        let registration = app.backend.as_mut().ok_or_else(|| {
                            "Paper files were installed, but the backend is offline; register this directory after reconnecting.".to_string()
                        }).and_then(|backend| backend.register_server(&name, &directory));
                        match registration {
                            Ok(profile) => {
                                app.server_profiles.push(profile);
                                app.server_count = app.server_profiles.len();
                                app.created_server_directory = Some(directory.clone());
                                app.paper_message = format!(
                                    "Paper {} build {} installed and verified. eula.txt was created with eula=false.",
                                    version, build.id
                                );
                            }
                            Err(error) => {
                                app.created_server_directory = Some(directory.clone());
                                app.paper_message = format!("Paper files installed, but profile registration failed: {error}");
                            }
                        }
                    }
                    Err(error) => app.paper_message = format!("Server creation failed: {error}"),
                }
                cx.notify();
            });
        }).detach();
    }

    fn import_existing_server(&mut self, cx: &mut Context<Self>) {
        if self.paper_loading {
            return;
        }
        let name = self.server_name_input.trim().to_owned();
        let directory = self.server_directory_input.trim().to_owned();
        if name.is_empty() || directory.is_empty() {
            self.paper_message = "Enter a server name and an existing server directory.".to_string();
            cx.notify();
            return;
        }
        self.paper_loading = true;
        self.start_loading_animation(cx);
        self.paper_message = "Scanning server directory and checking cached metadata...".to_string();
        let scanner = self.metadata_scanner.clone();
        let path = std::path::PathBuf::from(directory.clone());
        cx.notify();
        let task = cx.background_spawn(async move { scanner.scan(&path) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.paper_loading = false;
                match result {
                    Ok(metadata) => {
                        let summary = format!(
                            "{} · Minecraft {} · {} plugin JAR(s) · EULA {} · worlds: {}",
                            metadata.server_type,
                            metadata.minecraft_version.as_deref().unwrap_or("unknown"),
                            metadata.plugin_count,
                            if metadata.eula_accepted { "accepted" } else { "not accepted" },
                            if metadata.worlds.is_empty() { "none detected".to_string() } else { metadata.worlds.join(", ") }
                        );
                        app.detected_metadata = Some(metadata);
                        match app.backend.as_mut() {
                            Some(backend) => match backend.register_server(&name, &directory) {
                                Ok(profile) => {
                                    if !app.server_profiles.iter().any(|existing| existing.directory == profile.directory) {
                                        app.server_profiles.push(profile);
                                    }
                                    app.server_count = app.server_profiles.len();
                                    app.paper_message = format!("Existing server imported. {summary}");
                                }
                                Err(error) => app.paper_message = format!("Scan complete ({summary}), but import failed: {error}"),
                            },
                            None => app.paper_message = format!("Scan complete ({summary}), but backend is offline."),
                        }
                    }
                    Err(error) => {
                        app.detected_metadata = None;
                        app.paper_message = format!("Could not scan server directory: {error}");
                    }
                }
                cx.notify();
            });
        }).detach();
    }

    fn update_paper_server(&mut self, cx: &mut Context<Self>) {
        if self.paper_loading {
            return;
        }
        if !self.update_confirmed_stopped {
            self.paper_message = "Confirm that the Minecraft server is fully stopped before updating.".to_string();
            cx.notify();
            return;
        }
        let Some(metadata) = self.detected_metadata.clone() else {
            self.paper_message = "Scan a Paper server before updating it.".to_string();
            cx.notify();
            return;
        };
        let (Some(version), Some(installed_build), Some(jar_name)) = (
            metadata.minecraft_version,
            metadata.paper_build,
            metadata.jar_name,
        ) else {
            self.paper_message = "The installed Paper version/build could not be detected from its JAR name.".to_string();
            cx.notify();
            return;
        };
        if metadata.server_type != "Paper" {
            self.paper_message = "Automatic updates are currently supported for Paper servers only.".to_string();
            cx.notify();
            return;
        }
        let directory = self.server_directory_input.trim().to_owned();
        if directory.is_empty() {
            self.paper_message = "Enter the server directory to update.".to_string();
            cx.notify();
            return;
        }
        self.paper_loading = true;
        self.start_loading_animation(cx);
        self.paper_message = format!("Downloading and verifying the latest stable Paper build for {version}...");
        self.update_confirmed_stopped = false;
        cx.notify();
        let path = std::path::PathBuf::from(directory);
        let task = cx.background_spawn(async move {
            let api = PaperApi::new()?;
            api.update_server_jar(&version, installed_build, &jar_name, &path)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.paper_loading = false;
                match result {
                    Ok(build) => {
                        app.metadata_scanner.invalidate(std::path::Path::new(&app.server_directory_input));
                        app.detected_metadata = app.metadata_scanner.scan(std::path::Path::new(&app.server_directory_input)).ok();
                        app.paper_message = format!(
                            "Paper updated to build {}. The previous JAR was kept as a .bloodmc-backup file.",
                            build.id
                        );
                    }
                    Err(error) => app.paper_message = format!("Paper update failed: {error}"),
                }
                cx.notify();
            });
        }).detach();
    }

    fn accept_server_eula(&mut self, cx: &mut Context<Self>) {
        let Some(directory) = self.created_server_directory.as_ref() else {
            self.paper_message = "Create a Paper server before accepting its EULA.".to_string();
            cx.notify();
            return;
        };
        let eula_path = std::path::Path::new(directory).join("eula.txt");
        let content = "# By changing the setting below to TRUE you are indicating your agreement to the EULA (https://aka.ms/MinecraftEULA).\neula=true\n";
        self.paper_message = match std::fs::write(&eula_path, content) {
            Ok(()) => "EULA acceptance saved. You confirmed that you agree to the Minecraft EULA.".to_string(),
            Err(error) => format!("Could not update eula.txt: {error}"),
        };
        cx.notify();
    }

    fn register_server(&mut self) {
        let name = self.server_name_input.trim().to_owned();
        let directory = self.server_directory_input.trim().to_owned();
        if name.is_empty() || directory.is_empty() {
            self.detail = "Enter both a server name and a directory.".to_string();
            return;
        }

        match self.backend.as_mut() {
            Some(backend) => match backend.register_server(&name, &directory) {
                Ok(profile) => {
                    let events = backend.poll_events().unwrap_or_default();
                    let registered_event_received = events
                        .iter()
                        .any(|event| event.event == "server.registered");
                    self.server_profiles.push(profile);
                    self.server_count = self.server_profiles.len();
                    self.server_name_input.clear();
                    self.server_directory_input.clear();
                    self.active_input = InputTarget::None;
                    self.detail = if registered_event_received {
                        "server.registered event received. Profile saved; no server files were changed.".to_string()
                    } else {
                        "Server profile registered. No server files were changed.".to_string()
                    };
                }
                Err(error) => {
                    let events = backend.poll_events().unwrap_or_default();
                    let event_message = events
                        .iter()
                        .find(|event| event.event == "system.error")
                        .and_then(|event| event.payload.get("message"))
                        .and_then(|message| message.as_str())
                        .map(str::to_owned);
                    self.detail = event_message.unwrap_or(error);
                },
            },
            None => self.detail = "Backend is offline. Start the Blood backend before registering servers.".to_string(),
        }
    }


    fn scan_content_inventory(&mut self, cx: &mut Context<Self>) {
        if self.content_loading { return; }
        let directory = if self.content_server_directory.is_empty() {
            self.server_profiles.first().map(|profile| profile.directory.clone()).unwrap_or_default()
        } else { self.content_server_directory.clone() };
        if directory.is_empty() {
            self.content_message = "Register or import a server before scanning plugins.".to_string();
            cx.notify();
            return;
        }
        self.content_server_directory = directory.clone();
        self.content_loading = true;
        self.content_message = "Scanning plugins and world datapacks...".to_string();
        cx.notify();
        let task = cx.background_spawn(async move {
            ContentManager::new()?.inventory(std::path::Path::new(&directory))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.content_loading = false;
                match result {
                    Ok(items) => {
                        app.content_message = format!("Found {} installed plugin(s) and datapack(s).", items.len());
                        app.installed_content = items;
                        app.selected_content_ids.clear();
                    }
                    Err(error) => app.content_message = format!("Inventory scan failed: {error}"),
                }
                cx.notify();
            });
        }).detach();
    }

    fn search_modrinth(&mut self, cx: &mut Context<Self>) {
        if self.content_loading { return; }
        let query = self.content_query.trim().to_owned();
        let kind = self.content_kind;
        self.content_loading = true;
        self.content_message = format!("Searching Modrinth for {} projects...", kind.as_str());
        cx.notify();
        let task = cx.background_spawn(async move {
            ContentManager::new()?.search(&query, kind)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.content_loading = false;
                match result {
                    Ok(items) => {
                        app.content_message = format!("Found {} project candidate(s).", items.len());
                        app.content_results = items;
                    }
                    Err(error) => app.content_message = format!("Modrinth search failed: {error}"),
                }
                cx.notify();
            });
        }).detach();
    }

    fn install_modrinth_project(&mut self, project_id: String, kind: ContentKind, cx: &mut Context<Self>) {
        if self.content_loading { return; }
        if !self.content_server_stopped_confirmed {
            self.content_message = "Confirm that the Minecraft server is fully stopped before installing content.".to_string();
            cx.notify();
            return;
        }
        let directory = if self.content_server_directory.is_empty() {
            self.server_profiles.first().map(|profile| profile.directory.clone()).unwrap_or_default()
        } else { self.content_server_directory.clone() };
        if directory.is_empty() {
            self.content_message = "Select a server before installing content.".to_string();
            cx.notify();
            return;
        }
        let world = self.content_world.trim().to_owned();
        let scanner = self.metadata_scanner.clone();
        let path = std::path::PathBuf::from(directory.clone());
        self.content_loading = true;
        self.content_server_stopped_confirmed = false;
        self.content_message = "Resolving a compatible version and verifying its SHA-512 hash...".to_string();
        cx.notify();
        let task = cx.background_spawn(async move {
            let metadata = scanner.scan(&path)?;
            if metadata.minecraft_version.is_none() {
                return Err("BloodMC could not detect the server's Minecraft version. Rename the server JAR to include its version or identify it before installing.".to_string());
            }
            let loader = match metadata.server_type.as_str() {
                "Paper" => Some("paper"),
                "Purpur" => Some("purpur"),
                "Spigot" => Some("spigot"),
                "CraftBukkit" => Some("bukkit"),
                _ => None,
            };
            let manager = ContentManager::new()?;
            manager.install(
                &path,
                &project_id,
                kind,
                metadata.minecraft_version.as_deref(),
                loader,
                if kind == ContentKind::Datapack { Some(world.as_str()) } else { None },
            )?;
            manager.inventory(&path)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.content_loading = false;
                match result {
                    Ok(items) => {
                        app.installed_content = items;
                        app.selected_content_ids.clear();
                        app.content_message = "Content installed and verified successfully.".to_string();
                    }
                    Err(error) => app.content_message = format!("Installation failed: {error}"),
                }
                cx.notify();
            });
        }).detach();
    }


    fn check_content_updates(&mut self, cx: &mut Context<Self>) {
        if self.content_loading { return; }
        let directory = self.content_server_directory.clone();
        if directory.is_empty() {
            self.content_message = "Select a server before checking updates.".to_string();
            cx.notify();
            return;
        }
        let scanner = self.metadata_scanner.clone();
        let path = std::path::PathBuf::from(directory);
        self.content_loading = true;
        self.content_message = "Checking compatible Modrinth versions...".to_string();
        cx.notify();
        let task = cx.background_spawn(async move {
            let metadata = scanner.scan(&path)?;
            if metadata.minecraft_version.is_none() {
                return Err("BloodMC could not detect the server's Minecraft version. Identify it before checking updates.".to_string());
            }
            let loader = match metadata.server_type.as_str() {
                "Paper" => Some("paper"),
                "Purpur" => Some("purpur"),
                "Spigot" => Some("spigot"),
                "CraftBukkit" => Some("bukkit"),
                _ => None,
            };
            ContentManager::new()?.check_updates(&path, metadata.minecraft_version.as_deref(), loader)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.content_loading = false;
                match result {
                    Ok(items) => {
                        let count = items.iter().filter(|item| item.update_available).count();
                        app.installed_content = items;
                        app.selected_content_ids.clear();
                        app.content_message = format!("{count} compatible update(s) available.");
                    }
                    Err(error) => app.content_message = format!("Update check failed: {error}"),
                }
                cx.notify();
            });
        }).detach();
    }

    fn toggle_content_selection(&mut self, id: String) {
        if self.selected_content_ids.iter().any(|selected| selected == &id) {
            self.selected_content_ids.retain(|selected| selected != &id);
        } else {
            self.selected_content_ids.push(id);
        }
    }

    fn update_selected_content(&mut self, cx: &mut Context<Self>) {
        if self.content_loading { return; }
        if !self.content_server_stopped_confirmed {
            self.content_message = "Confirm that the Minecraft server is fully stopped before updating plugins or datapacks.".to_string();
            cx.notify();
            return;
        }
        if self.selected_content_ids.is_empty() {
            self.content_message = "Select one or more BloodMC-managed entries first.".to_string();
            cx.notify();
            return;
        }
        let directory = self.content_server_directory.clone();
        let selected = self.selected_content_ids.clone();
        let scanner = self.metadata_scanner.clone();
        let path = std::path::PathBuf::from(directory);
        self.content_loading = true;
        self.content_server_stopped_confirmed = false;
        self.content_message = format!("Preparing {} update(s); downloads are verified before replacement...", selected.len());
        cx.notify();
        let task = cx.background_spawn(async move {
            let metadata = scanner.scan(&path)?;
            if metadata.minecraft_version.is_none() {
                return Err("BloodMC could not detect the server's Minecraft version. Identify it before updating.".to_string());
            }
            let loader = match metadata.server_type.as_str() {
                "Paper" => Some("paper"),
                "Purpur" => Some("purpur"),
                "Spigot" => Some("spigot"),
                "CraftBukkit" => Some("bukkit"),
                _ => None,
            };
            let manager = ContentManager::new()?;
            let count = manager.update_many(&path, &selected, metadata.minecraft_version.as_deref(), loader)?;
            let inventory = manager.inventory(&path)?;
            Ok::<_, String>((count, inventory))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.content_loading = false;
                match result {
                    Ok((count, items)) => {
                        app.installed_content = items;
                        app.selected_content_ids.clear();
                        app.content_message = format!("{count} update(s) installed successfully; previous files are backed up.");
                    }
                    Err(error) => app.content_message = format!("Batch update cancelled or rolled back: {error}"),
                }
                cx.notify();
            });
        }).detach();
    }

    fn handle_keystroke(&mut self, keystroke: &Keystroke, cx: &mut Context<Self>) {
        if !matches!(self.page, Page::Servers | Page::Plugins) || self.active_input == InputTarget::None {
            return;
        }

        if keystroke.key == "tab" {
            self.active_input = match self.active_input {
                InputTarget::Name => InputTarget::Directory,
                InputTarget::Directory => InputTarget::Name,
                InputTarget::ContentQuery => InputTarget::ContentWorld,
                InputTarget::ContentWorld => InputTarget::ContentQuery,
                InputTarget::None => InputTarget::Name,
            };
        } else if keystroke.key == "enter" {
            self.active_input = match self.active_input {
                InputTarget::Name => InputTarget::Directory,
                InputTarget::Directory => InputTarget::None,
                InputTarget::ContentQuery => InputTarget::None,
                InputTarget::ContentWorld => InputTarget::None,
                InputTarget::None => InputTarget::Name,
            };
        } else if keystroke.key == "escape" {
            self.active_input = InputTarget::None;
        } else if keystroke.key == "backspace" {
            match self.active_input {
                InputTarget::Name => { self.server_name_input.pop(); }
                InputTarget::Directory => { self.server_directory_input.pop(); }
                InputTarget::ContentQuery => { self.content_query.pop(); }
                InputTarget::ContentWorld => { self.content_world.pop(); }
                InputTarget::None => {}
            }
        } else if let Some(character) = keystroke.key_char.as_ref() {
            if !character.chars().any(char::is_control) {
                match self.active_input {
                    InputTarget::Name => self.server_name_input.push_str(character),
                    InputTarget::Directory => self.server_directory_input.push_str(character),
                    InputTarget::ContentQuery => self.content_query.push_str(character),
                    InputTarget::ContentWorld => self.content_world.push_str(character),
                    InputTarget::None => {}
                }
            }
        }
        cx.notify();
    }
}

impl Render for BloodMcApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.page;
        let heading = selected.title();
        let description = selected.description();
        let connection = self.connection.clone();
        let detail = self.detail.clone();
        let server_count = self.server_count;
        let server_profiles = self.server_profiles.clone();
        let server_name_input = self.server_name_input.clone();
        let server_directory_input = self.server_directory_input.clone();
        let active_input = self.active_input;
        let paper_versions = self.paper_versions.clone();
        let paper_builds = self.paper_builds.clone();
        let paper_selected_version = self.paper_selected_version.clone();
        let paper_selected_build = self.paper_selected_build;
        let created_server_directory = self.created_server_directory.clone();
        let paper_loading = self.paper_loading;
        let loading_frame = self.loading_frame;
        let update_confirmed_stopped = self.update_confirmed_stopped;
        let paper_message = self.paper_message.clone();
        let detected_metadata = self.detected_metadata.clone();
        let content_query = self.content_query.clone();
        let content_world = self.content_world.clone();
        let content_kind = self.content_kind;
        let content_server_directory = self.content_server_directory.clone();
        let content_results = self.content_results.clone();
        let installed_content = self.installed_content.clone();
        let selected_content_ids = self.selected_content_ids.clone();
        let content_message = self.content_message.clone();
        let content_loading = self.content_loading;
        let content_server_stopped_confirmed = self.content_server_stopped_confirmed;
        let update_loading = self.update_loading;
        let update_message = self.update_message.clone();
        let update_info = self.update_info.clone();

        let main_panel = if selected == Page::Dashboard {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div().flex().gap_3()
                        .child(stat_card("Registered servers", server_count.to_string()))
                        .child(stat_card("Backend", if self.backend.is_some() { "Connected" } else { "Offline" }))
                )
                .child(
                    div().flex().flex_col().gap_3().p_4()
                        .bg(rgb(0x1d171b)).border_1().border_color(rgb(0x453039)).rounded_lg()
                        .child(div().flex().items_center().justify_between()
                            .child(div().flex().flex_col().gap_1()
                                .child(div().text_lg().text_color(rgb(0xf0f0f5)).child("Your Minecraft setup"))
                                .child(div().text_sm().text_color(rgb(0xa6a9ba)).child(
                                    if self.backend.is_some() { "Blood is connected and your server registry is ready." } else { "Blood could not connect. Check the backend before managing servers." }
                                )))
                            .child(div().px_3().py_2().rounded_md()
                                .bg(if self.backend.is_some() { rgb(0x203b2c) } else { rgb(0x47232b) })
                                .text_sm().text_color(if self.backend.is_some() { rgb(0x9be0ad) } else { rgb(0xffb4c0) })
                                .child(if self.backend.is_some() { "● Connected" } else { "● Offline" }))
                        )
                        .child(div().text_xs().text_color(rgb(0x85899b)).child(detail.clone()))
                        .child(div().flex().gap_2()
                            .child(div().id("home-refresh").px_3().py_2().bg(rgb(0x30252b)).hover(|style| style.bg(rgb(0x49303a)))
                                .rounded_md().cursor_pointer().text_color(rgb(0xffffff)).text_sm()
                                .on_click(cx.listener(|this, _, _, cx| { this.refresh_servers(); cx.notify(); }))
                                .child("Refresh"))
                            .child(div().id("home-open-servers").px_3().py_2().bg(rgb(0xb9233e)).hover(|style| style.bg(rgb(0xc93650)))
                                .rounded_md().cursor_pointer().text_color(rgb(0xffffff)).text_sm()
                                .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Servers; cx.notify(); }))
                                .child("Manage servers"))
                        )
                )
                .child(
                    div().flex().flex_col().gap_3()
                        .child(div().flex().items_center().justify_between()
                            .child(div().text_lg().text_color(rgb(0xf0f0f5)).child("Your servers"))
                            .child(div().text_xs().text_color(rgb(0x9296a8)).child(format!("{} registered", server_profiles.len()))))
                        .children(server_profiles.iter().map(|profile| {
                            div().flex().items_center().justify_between().gap_3().p_3()
                                .bg(rgb(0x1d171b)).border_1().border_color(rgb(0x453039)).rounded_lg()
                                .child(div().flex().flex_col().gap_1().flex_1()
                                    .child(div().text_sm().text_color(rgb(0xffffff)).child(profile.name.clone()))
                                    .child(div().text_xs().text_color(rgb(0x9296a8)).child(profile.directory.clone())))
                                .child(div().px_2().py_1().rounded_md().bg(rgb(0x292026))
                                    .text_xs().text_color(rgb(0xc7c8d2)).child("Registered"))
                        }))
                        .when(server_profiles.is_empty(), |this| this.child(
                            div().flex().flex_col().gap_2().p_4()
                                .bg(rgb(0x1d171b)).border_1().border_color(rgb(0x453039)).rounded_lg()
                                .child(div().text_sm().text_color(rgb(0xffffff)).child("No servers added yet"))
                                .child(div().text_sm().text_color(rgb(0xa6a9ba)).child("Create a new Paper server or import a folder you already use."))
                                .child(div().id("home-add-first-server").px_3().py_2().w(px(180.0))
                                    .bg(rgb(0xb9233e)).hover(|style| style.bg(rgb(0xc93650)))
                                    .rounded_md().cursor_pointer().text_sm().text_color(rgb(0xffffff))
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Servers; cx.notify(); }))
                                    .child("Add your first server"))
                        ))
                )
                .child(
                    div().flex().flex_col().gap_3()
                        .child(div().text_lg().text_color(rgb(0xf0f0f5)).child("Quick actions"))
                        .child(div().flex().gap_3()
                            .child(div().flex_1().flex().flex_col().gap_1().p_3()
                                .bg(rgb(0x241a20)).border_1().border_color(rgb(0x50313b)).rounded_lg()
                                .child(div().text_sm().text_color(rgb(0xffffff)).child("Discover content"))
                                .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("Find plugins and datapacks on Modrinth."))
                                .child(div().id("home-browse-content").mt_2().px_3().py_2().bg(rgb(0xb9233e))
                                    .rounded_md().cursor_pointer().text_sm().text_color(rgb(0xffffff))
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Plugins; cx.notify(); }))
                                    .child("Browse content")))
                            .child(div().flex_1().flex().flex_col().gap_1().p_3()
                                .bg(rgb(0x1d171b)).border_1().border_color(rgb(0x453039)).rounded_lg()
                                .child(div().text_sm().text_color(rgb(0xffffff)).child("Add a server"))
                                .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("Create a Paper server or import an existing one."))
                                .child(div().id("home-add-server").mt_2().px_3().py_2().bg(rgb(0x30252b))
                                    .rounded_md().cursor_pointer().text_sm().text_color(rgb(0xffffff))
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Servers; cx.notify(); }))
                                    .child("Open server setup")))
                        )
                )
        } else if selected == Page::Servers {
            div()
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
                .bg(rgb(0x1d171b))
                .border_1()
                .border_color(rgb(0x453039))
                .rounded_lg()
                .child(div().text_lg().text_color(rgb(0xf0f0f5)).child("Register a local Paper profile"))
                .child(div().text_sm().text_color(rgb(0x9296a8)).child("Start with a name and folder. Then choose whether to create a new Paper server, import an existing server, or register a profile only."))
                .child(div().text_sm().text_color(rgb(0xffc0ca)).child("Server details")).child(
                    div()
                        .id("server-name-input")
                        .flex()
                        .flex_col()
                        .gap_1()
                        .p_3()
                        .bg(if active_input == InputTarget::Name { rgb(0x451b27) } else { rgb(0x292026) })
                        .border_1()
                        .border_color(if active_input == InputTarget::Name { rgb(0xd43b52) } else { rgb(0x383b4b) })
                        .rounded_md()
                                        .on_click(cx.listener(|this, _, _, cx| { this.active_input = InputTarget::Name; cx.notify(); }))
                        .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("SERVER NAME"))
                        .child(div().text_sm().text_color(rgb(0xffffff)).child(if server_name_input.is_empty() { "e.g. Survival".to_string() } else { server_name_input.clone() })),
                )
                .child(
                    div()
                        .id("server-directory-input")
                        .flex()
                        .flex_col()
                        .gap_1()
                        .p_3()
                        .bg(if active_input == InputTarget::Directory { rgb(0x451b27) } else { rgb(0x292026) })
                        .border_1()
                        .border_color(if active_input == InputTarget::Directory { rgb(0xd43b52) } else { rgb(0x383b4b) })
                        .rounded_md()
                        .on_click(cx.listener(|this, _, _, cx| { this.active_input = InputTarget::Directory; cx.notify(); }))
                        .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("SERVER DIRECTORY"))
                        .child(div().text_sm().text_color(rgb(0xffffff)).child(if server_directory_input.is_empty() { "e.g. C:\\Minecraft\\Survival".to_string() } else { server_directory_input.clone() })),
                )

                .child(div().text_sm().text_color(rgb(0xffc0ca)).child("Create a new Paper server"))
                .child(
                    div()
                        .id("load-paper-versions")
                        .px_3()
                        .py_2()
                        .w(px(220.0))
                        .bg(rgb(0xa8213a))
                        .hover(|style| style.bg(rgb(0xb52f43)))
                        .rounded_md()
                        .cursor_pointer()
                        .text_color(rgb(0xffffff))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.load_paper_versions(cx);
                        }))
                        .child(if paper_loading { ["◴ Loading Paper versions", "◷ Loading Paper versions", "◶ Loading Paper versions", "◵ Loading Paper versions"][loading_frame] } else { "Load Paper versions" }),
                )
                .child(div().text_sm().text_color(rgb(0xa6a9ba)).child(paper_message.clone()))
                .children(detected_metadata.iter().map(|metadata| {
                    let summary = format!(
                        "Detected: {} · MC {} · {} plugin(s) · {}",
                        metadata.server_type,
                        metadata.minecraft_version.as_deref().unwrap_or("unknown"),
                        metadata.plugin_count,
                        if metadata.eula_accepted { "EULA accepted" } else { "EULA not accepted" }
                    );
                    div().p_3().bg(rgb(0x29191c)).border_1().border_color(rgb(0x77303a)).rounded_md()
                        .text_sm().text_color(rgb(0xf0c4c8)).child(summary)
                }))
                .children(detected_metadata.iter().filter(|metadata| metadata.server_type == "Paper" && metadata.paper_build.is_some() && metadata.minecraft_version.is_some()).map(|metadata| {
                    let installed = metadata.paper_build.unwrap_or_default();
                    let version = metadata.minecraft_version.as_deref().unwrap_or("unknown");
                    div().flex().flex_col().gap_2().p_3().bg(rgb(0x24171b)).border_1().border_color(rgb(0x77303a)).rounded_md()
                        .child(div().text_sm().text_color(rgb(0xffd5dc)).child(format!("Installed Paper: {version} · build {installed}")))
                        .child(div().id("confirm-server-stopped").px_3().py_2().bg(if update_confirmed_stopped { rgb(0x6f202e) } else { rgb(0x451b27) }).rounded_md().cursor_pointer().text_color(rgb(0xffffff))
                            .on_click(cx.listener(|this, _, _, cx| { this.update_confirmed_stopped = !this.update_confirmed_stopped; cx.notify(); }))
                            .child(if update_confirmed_stopped { "✓ Server stopped — confirmed" } else { "Confirm server is fully stopped" }))
                        .child(div().id("update-paper-build").px_3().py_2().bg(rgb(0xb9233e)).hover(|style| style.bg(rgb(0xc12b43))).rounded_md().cursor_pointer().text_color(rgb(0xffffff))
                            .on_click(cx.listener(|this, _, _, cx| this.update_paper_server(cx)))
                            .child(if paper_loading { "Updating Paper..." } else { "Update to latest stable build" }))
                }))
                .children(paper_versions.iter().map(|version| {
                    let version = version.clone();
                    let selected = paper_selected_version.as_deref() == Some(version.as_str());
                    let selected_version = version.clone();
                    div()
                        .id(format!("paper-version-{version}"))
                        .p_2()
                        .bg(if selected { rgb(0x451b27) } else { rgb(0x292026) })
                        .rounded_md()
                        .cursor_pointer()
                        .text_sm()
                        .text_color(rgb(0xd8d9e2))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.load_paper_builds(selected_version.clone(), cx);
                        }))
                        .child(version)
                }))
                .child(div().text_sm().text_color(rgb(0xa6a9ba)).child(
                    paper_selected_version
                        .as_ref()
                        .map(|version| format!("Builds for {version}"))
                        .unwrap_or_else(|| "Select a Minecraft version to load its builds.".to_string())
                ))
                .children(paper_builds.iter().map(|build| {
                    let build_id = build.id;
                    let selected = paper_selected_build == Some(build_id);
                    div()
                        .id(format!("paper-build-{build_id}"))
                        .p_2()
                        .bg(if selected { rgb(0x451b27) } else { rgb(0x292026) })
                        .rounded_md()
                        .cursor_pointer()
                        .text_sm()
                        .text_color(if build.channel == "STABLE" { rgb(0x8ed6a2) } else { rgb(0xe4c17a) })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.paper_selected_build = Some(build_id);
                            this.paper_message = format!("Selected Paper build {build_id}.");
                            cx.notify();
                        }))
                        .child(format!("Build {} · {}", build.id, build.channel))
                }))
                .child(
                    div()
                        .id("create-paper-server")
                        .px_3()
                        .py_2()
                        .w(px(220.0))
                        .bg(rgb(0x26734b))
                        .hover(|style| style.bg(rgb(0x318d5e)))
                        .rounded_md()
                        .cursor_pointer()
                        .text_color(rgb(0xffffff))
                        .on_click(cx.listener(|this, _, _, cx| this.create_paper_server(cx)))
                        .child(if paper_loading { ["◴ Working...", "◷ Working...", "◶ Working...", "◵ Working..."][loading_frame] } else { "Create Paper server" }),
                )
                .child(div().text_xs().text_color(rgb(0x9296a8)).child(
                    "New servers start with eula=false. Read the Minecraft EULA before accepting it."
                ))
                .children(created_server_directory.iter().map(|_| {
                    div()
                        .id("accept-paper-eula")
                        .px_3()
                        .py_2()
                        .w(px(240.0))
                        .bg(rgb(0xb9233e))
                        .rounded_md()
                        .cursor_pointer()
                        .text_color(rgb(0xffffff))
                        .on_click(cx.listener(|this, _, _, cx| this.accept_server_eula(cx)))
                        .child("I accept the Minecraft EULA")
                }))
                .child(div().text_sm().text_color(rgb(0xffc0ca)).child("Import an existing server"))
                .child(
                    div()
                        .id("import-existing-server")
                        .px_3()
                        .py_2()
                        .w(px(230.0))
                        .bg(rgb(0xb9233e))
                        .hover(|style| style.bg(rgb(0xb52f43)))
                        .rounded_md()
                        .cursor_pointer()
                        .text_color(rgb(0xffffff))
                        .on_click(cx.listener(|this, _, _, cx| this.import_existing_server(cx)))
                        .child(if paper_loading { ["◴ Scanning...", "◷ Scanning...", "◶ Scanning...", "◵ Scanning..."][loading_frame] } else { "Scan & import existing server" }),
                )
                .child(div().text_sm().text_color(rgb(0xffc0ca)).child("Register a profile only"))
                .child(
                    div()
                        .id("register-server")
                        .px_3()
                        .py_2()
                        .w(px(180.0))
                        .bg(rgb(0xb9233e))
                        .hover(|style| style.bg(rgb(0xc12b43)))
                        .rounded_md()
                        .cursor_pointer()
                        .text_color(rgb(0xffffff))
                        .on_click(cx.listener(|this, _, _, cx| { this.register_server(); cx.notify(); }))
                        .child("Register profile"),
                )
                .child(div().text_sm().text_color(rgb(0xa6a9ba)).child(format!("Registered profiles ({})", server_profiles.len())))
                .children(server_profiles.iter().map(|profile| {
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .p_3()
                        .bg(rgb(0x292026))
                        .rounded_md()
                        .child(div().text_sm().text_color(rgb(0xffffff)).child(profile.name.clone()))
                        .child(div().text_xs().text_color(rgb(0x9296a8)).child(profile.directory.clone()))
                }))
                .child(div().text_xs().text_color(rgb(0x85899b)).child(detail.clone()))

        } else if selected == Page::Plugins {
            div()
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
                .bg(rgb(0x1d171b))
                .border_1()
                .border_color(rgb(0x453039))
                .rounded_lg()
                .child(div().text_lg().text_color(rgb(0xf0f0f5)).child("Discover & manage content"))
                .child(div().text_xs().text_color(rgb(0x9296a8)).child("Find plugins and datapacks, then manage them for one selected server."))
                .child(div().text_sm().text_color(rgb(0xffc0ca)).child("Target server"))
                .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("Choose the server you want to manage. Install and update actions require it to be stopped."))
                .child(div().id("confirm-content-server-stopped").px_3().py_2().w(px(250.0))
                    .bg(if content_server_stopped_confirmed { rgb(0x26734b) } else { rgb(0x39252d) })
                    .rounded_md().cursor_pointer().text_color(rgb(0xffffff))
                    .on_click(cx.listener(|this, _, _, cx| { this.content_server_stopped_confirmed = !this.content_server_stopped_confirmed; cx.notify(); }))
                    .child(if content_server_stopped_confirmed { "✓ Server stopped — confirmed" } else { "Confirm server is fully stopped" }))
                .children(server_profiles.iter().map(|profile| {
                    let directory = profile.directory.clone();
                    let is_selected = content_server_directory == directory;
                    div().id(format!("content-server-{}", profile.name)).p_2().rounded_md()
                        .bg(if is_selected { rgb(0x451b27) } else { rgb(0x292026) })
                        .cursor_pointer().text_sm().text_color(rgb(0xe8e8ee))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.content_server_directory = directory.clone();
                            this.content_server_stopped_confirmed = false;
                            this.installed_content.clear();
                            this.selected_content_ids.clear();
                            this.content_message = "Server selected. Scan its content to refresh the inventory.".to_string();
                            cx.notify();
                        }))
                        .child(format!("{} · {}", profile.name, profile.directory))
                }))
                .child(div().id("scan-content").px_3().py_2().w(px(190.0)).bg(rgb(0x39252d)).rounded_md().cursor_pointer()
                    .text_color(rgb(0xffffff)).on_click(cx.listener(|this, _, _, cx| this.scan_content_inventory(cx)))
                    .child(if content_loading { "Working..." } else { "Scan installed content" }))
                .child(div().text_sm().text_color(rgb(0xffc0ca)).child("Browse by content type"))
                .child(div().flex().gap_2()
                    .child(div().id("content-kind-plugin").px_3().py_2().rounded_md().cursor_pointer()
                        .bg(if content_kind == ContentKind::Plugin { rgb(0xa8213a) } else { rgb(0x292b38) })
                        .text_sm().text_color(rgb(0xffffff))
                        .on_click(cx.listener(|this, _, _, cx| { this.content_kind = ContentKind::Plugin; cx.notify(); }))
                        .child("Plugins"))
                    .child(div().id("content-kind-datapack").px_3().py_2().rounded_md().cursor_pointer()
                        .bg(if content_kind == ContentKind::Datapack { rgb(0xa8213a) } else { rgb(0x292b38) })
                        .text_sm().text_color(rgb(0xffffff))
                        .on_click(cx.listener(|this, _, _, cx| { this.content_kind = ContentKind::Datapack; cx.notify(); }))
                        .child("Datapacks")))
                .child(div().id("content-query-input").p_3().bg(if active_input == InputTarget::ContentQuery { rgb(0x451b27) } else { rgb(0x292026) })
                    .border_1().border_color(if active_input == InputTarget::ContentQuery { rgb(0xd43b52) } else { rgb(0x383b4b) })
                    .rounded_md().cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| { this.active_input = InputTarget::ContentQuery; cx.notify(); }))
                    .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("MODRINTH SEARCH"))
                    .child(div().text_sm().text_color(rgb(0xffffff)).child(if content_query.is_empty() { "Click and type a project name".to_string() } else { content_query.clone() })))
                .child(div().id("content-world-input").p_3().bg(if active_input == InputTarget::ContentWorld { rgb(0x451b27) } else { rgb(0x292026) })
                    .border_1().border_color(if active_input == InputTarget::ContentWorld { rgb(0xd43b52) } else { rgb(0x383b4b) })
                    .rounded_md().cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| { this.active_input = InputTarget::ContentWorld; cx.notify(); }))
                    .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("DATAPACK WORLD FOLDER"))
                    .child(div().text_sm().text_color(rgb(0xffffff)).child(content_world.clone())))
                .child(div().id("search-modrinth").px_3().py_2().w(px(180.0)).bg(rgb(0xb9233e)).rounded_md().cursor_pointer()
                    .text_color(rgb(0xffffff)).on_click(cx.listener(|this, _, _, cx| this.search_modrinth(cx)))
                    .child(if content_loading { "Searching..." } else { "Search Modrinth" }))
                .child(div().text_sm().text_color(rgb(0xa6a9ba)).child(content_message.clone()))
                .child(div().text_lg().text_color(rgb(0xf0f0f5)).child("Discover on Modrinth"))
                .children(content_results.iter().map(|project| {
                    let id = project.id.clone();
                    let kind = project.kind;
                    div().flex().flex_col().gap_1().p_3().bg(rgb(0x292026)).rounded_md()
                        .child(div().text_sm().text_color(rgb(0xffffff)).child(project.title.clone()))
                        .child(div().text_xs().text_color(rgb(0x9296a8)).child(project.description.clone()))
                        .child(div().text_xs().text_color(rgb(0x9296a8)).child(format!("{} downloads · {}", project.downloads, project.slug)))
                        .child(div().id(format!("install-content-{id}")).px_3().py_2().w(px(150.0)).bg(rgb(0x26734b)).rounded_md().cursor_pointer()
                            .text_sm().text_color(rgb(0xffffff))
                            .on_click(cx.listener(move |this, _, _, cx| this.install_modrinth_project(id.clone(), kind, cx)))
                            .child("Install & verify"))
                }))
                .when(content_results.is_empty(), |this| this.child(
                    div().p_3().bg(rgb(0x211b20)).rounded_md()
                        .child(div().text_sm().text_color(rgb(0xffffff)).child(
                            if content_query.is_empty() { "Search Modrinth to discover compatible plugins or datapacks." } else { "No projects found yet. Try another search term or switch the content type." }
                        ))
                ))
                .child(div().text_lg().text_color(rgb(0xf0f0f5)).child(format!("Installed on this server ({})", installed_content.len())))
                .children(installed_content.iter().map(|item| {
                    let id = item.id.clone();
                    let selected_item = selected_content_ids.iter().any(|selected| selected == &id);
                    let can_update = item.managed && item.update_available;
                    div().flex().flex_col().gap_1().p_3().bg(rgb(0x292026)).rounded_md()
                        .child(div().flex().items_center().justify_between()
                            .child(div().text_sm().text_color(rgb(0xffffff)).child(item.project_title.clone()))
                            .child(div().text_xs().text_color(rgb(0x9296a8)).child(if item.managed { if item.update_available { "Update available" } else { "Managed · current" } } else { "Detected" })))
                        .child(div().text_xs().text_color(rgb(0x9296a8)).child(format!("{} · {} · {}", item.kind.as_str(), item.version_number.as_deref().unwrap_or("version unknown"), item.install_path)))
                        .children(if can_update { Some(div().id(format!("select-content-{id}")).px_2().py_1().w(px(150.0))
                            .bg(if selected_item { rgb(0x6f202e) } else { rgb(0x39252d) }).rounded_md().cursor_pointer()
                            .text_sm().text_color(rgb(0xffffff))
                            .on_click(cx.listener(move |this, _, _, cx| { this.toggle_content_selection(id.clone()); cx.notify(); }))
                            .child(if selected_item { "✓ Selected" } else { "Select for update" })) } else { None })
                }))
                .when(installed_content.is_empty(), |this| this.child(
                    div().p_3().bg(rgb(0x211b20)).rounded_md()
                        .child(div().text_sm().text_color(rgb(0xffffff)).child("No installed content has been scanned for this server yet."))
                        .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("Choose Scan installed content above to build its inventory."))
                ))
                .child(div().id("check-content-updates").px_3().py_2().w(px(190.0)).bg(rgb(0x39252d)).rounded_md().cursor_pointer()
                    .text_color(rgb(0xffffff)).on_click(cx.listener(|this, _, _, cx| this.check_content_updates(cx)))
                    .child(if content_loading { "Checking..." } else { "Check for updates" }))
                .child(div().id("update-selected-content").px_3().py_2().w(px(210.0)).bg(rgb(0xb9233e)).rounded_md().cursor_pointer()
                    .text_color(rgb(0xffffff)).on_click(cx.listener(|this, _, _, cx| this.update_selected_content(cx)))
                    .child(format!("Update selected ({})", selected_content_ids.len())))
        } else if selected == Page::Settings {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div().flex().flex_col().gap_2().p_5()
                        .bg(rgb(0x1d171b)).border_1().border_color(rgb(0x453039)).rounded_lg()
                        .child(div().text_lg().text_color(rgb(0xffffff)).child("BloodMC updater"))
                        .child(div().text_sm().text_color(rgb(0xa6a9ba)).child(format!("Installed build · {}", AppUpdater::current_commit())))
                        .child(div().text_sm().text_color(rgb(0xd8d9e2)).child(update_message.clone()))
                        .child(div().flex().gap_2()
                            .child(div().id("check-app-updates").px_4().py_2().bg(rgb(0xb9233e)).hover(|style| style.bg(rgb(0xd3324e)))
                                .rounded_md().cursor_pointer().text_color(rgb(0xffffff))
                                .on_click(cx.listener(|this, _, _, cx| this.check_app_updates(cx)))
                                .child(if update_loading { "Checking..." } else { "Check for latest build" }))
                            .children(update_info.iter().map(|_| div().id("install-app-update").px_4().py_2()
                                .bg(rgb(0x7d2638)).hover(|style| style.bg(rgb(0xa52b43)))
                                .rounded_md().cursor_pointer().text_color(rgb(0xffffff))
                                .on_click(cx.listener(|this, _, _, cx| this.install_app_update(cx)))
                                .child(if update_loading { "Installing..." } else { "Download & restart" }))))
                )
                .children(update_info.iter().map(|info| {
                    let commit = info.commit.clone();
                    let tag = info.tag.clone();
                    let changelog = info.changelog.clone();
                    div().flex().flex_col().gap_2().p_5()
                        .bg(rgb(0x1d171b)).border_1().border_color(rgb(0x453039)).rounded_lg()
                        .child(div().text_lg().text_color(rgb(0xffffff)).child(format!("Latest build · {tag}")))
                        .child(div().text_xs().text_color(rgb(0xe38a99)).child(format!("Commit {commit} · {} MB", info.size / 1024 / 1024)))
                        .child(div().text_sm().text_color(rgb(0xd8d9e2)).child("What's changed"))
                        .child(div().text_sm().text_color(rgb(0xa6a9ba)).child(changelog))
                        .child(div().text_xs().text_color(rgb(0x8f8990)).child("The updater checks SHA-256 before replacing the running executable. The previous EXE is kept as a backup."))
                }))
                .child(
                    div().flex().flex_col().gap_2().p_5()
                        .bg(rgb(0x1d171b)).border_1().border_color(rgb(0x453039)).rounded_lg()
                        .child(div().text_lg().text_color(rgb(0xffffff)).child("Update behavior"))
                        .child(div().text_sm().text_color(rgb(0xa6a9ba)).child("BloodMC compares the installed executable hash with the release manifest. If the file is already identical, nothing is downloaded. Only changed release files are fetched; the executable is currently distributed as one signed-by-checksum file, so a changed EXE itself must be downloaded in full."))
                )
        } else {
            div()
                .flex()
                .flex_col()
                .gap_3()
                .p_5()
                .bg(rgb(0x1d171b))
                .border_1()
                .border_color(rgb(0x453039))
                .rounded_lg()
                .child(div().text_lg().text_color(rgb(0xffffff)).child(
                    if selected == Page::Console { "Live console is coming with Minecraft Core" } else { "Backups are not available yet" }
                ))
                .child(div().text_sm().text_color(rgb(0xa6a9ba)).child(description))
                .child(div().text_sm().text_color(rgb(0x9296a8)).child(
                    if selected == Page::Console {
                        "BloodMC will show real server output and lifecycle controls here once the backend supports them. No simulated console is shown."
                    } else {
                        "Backup creation and restore workflows are planned for BMC-006. Your server files are not changed from this page."
                    }
                ))
                .child(div().id("placeholder-open-servers").px_3().py_2().w(px(160.0))
                    .bg(rgb(0xb9233e)).hover(|style| style.bg(rgb(0xc93650)))
                    .rounded_md().cursor_pointer().text_sm().text_color(rgb(0xffffff))
                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Servers; cx.notify(); }))
                    .child("Open servers"))
        };

        div()
            .size_full()
            .flex()
            .bg(rgb(0x111014))
            .text_color(rgb(0xe8e8ee))
            .child(
                div()
                    .w(px(236.0))
                    .h_full()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .p_4()
                    .bg(rgb(0x171419))
                    .border_r_1()
                    .border_color(rgb(0x2b2d39))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().text_xl().text_color(rgb(0xffffff)).child("Blood"))
                            .child(div().text_xl().text_color(rgb(0xf04b65)).child("MC")),
                    )
                    .child(div().text_xs().text_color(rgb(0x777b8e)).child("MINECRAFT SERVER MANAGER"))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div().id("nav-dashboard").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Dashboard { rgb(0x451b27) } else { rgb(0x191216) })
                                    .text_color(if selected == Page::Dashboard { rgb(0xffd5dc) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Dashboard; cx.notify(); }))
                                    .child("Home"),
                            )
                            .child(
                                div().id("nav-servers").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Servers { rgb(0x451b27) } else { rgb(0x191216) })
                                    .text_color(if selected == Page::Servers { rgb(0xffd5dc) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Servers; cx.notify(); }))
                                    .child("Servers"),
                            )
                            .child(
                                div().id("nav-plugins").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Plugins { rgb(0x451b27) } else { rgb(0x191216) })
                                    .text_color(if selected == Page::Plugins { rgb(0xffd5dc) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Plugins; cx.notify(); }))
                                    .child("Content"),
                            )
                            .child(
                                div().id("nav-console").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Console { rgb(0x451b27) } else { rgb(0x191216) })
                                    .text_color(if selected == Page::Console { rgb(0xffd5dc) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Console; cx.notify(); }))
                                    .child("Console"),
                            )
                            .child(
                                div().id("nav-backups").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Backups { rgb(0x451b27) } else { rgb(0x191216) })
                                    .text_color(if selected == Page::Backups { rgb(0xffd5dc) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Backups; cx.notify(); }))
                                    .child("Backups"),
                            )
                            .child(
                                div().id("nav-settings").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Settings { rgb(0x451b27) } else { rgb(0x191216) })
                                    .text_color(if selected == Page::Settings { rgb(0xffd5dc) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Settings; cx.notify(); }))
                                    .child("Settings"),
                            ),
                    )
                    .child(div().mt_auto().flex().flex_col().gap_1()
                        .child(div().text_xs().text_color(rgb(0x777b8e)).child("BLOODMC"))
                        .child(div().text_xs().text_color(rgb(0x55515b)).child("Local-first server manager"))),
            )
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .p_6()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(div().text_2xl().text_color(rgb(0xffffff)).child(heading))
                                    .child(div().text_sm().text_color(rgb(0x9296a8)).child(description)),
                            )
                            .child(
                                div()
                                    .px_3()
                                    .py_2()
                                    .bg(rgb(0x292026))
                                    .rounded_md()
                                    .text_sm()
                                    .text_color(rgb(0xffa8b5))
                                    .child(connection),
                            ),
                    )
                    .child(main_panel),
            )
    }
}

fn stat_card(label: &'static str, value: impl IntoElement) -> impl IntoElement {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .bg(rgb(0x1d171b))
        .border_1()
        .border_color(rgb(0x453039))
        .rounded_lg()
        .child(div().text_sm().text_color(rgb(0x9296a8)).child(label))
        .child(div().text_2xl().text_color(rgb(0xffffff)).child(value))
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1120.0), px(720.0)), cx);
            let app = cx.new(|_| BloodMcApp::new());
            let keyboard_app = app.clone();
            cx.observe_keystrokes(move |event, _, cx| {
                let keystroke = event.keystroke.clone();
                keyboard_app.update(cx, |app, cx| app.handle_keystroke(&keystroke, cx))
            })
            .detach();
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                move |_, _| app,
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

mod ipc;
mod paper_api;
mod server_metadata;
mod content_manager;
mod text_field;
mod updater;

use paper_api::{PaperApi, PaperBuild};
use server_metadata::{ServerMetadata, ServerMetadataScanner};
use content_manager::{ContentKind, ContentManager, InstalledContent, ModrinthProject};
use text_field::TextField;
use updater::{AppUpdater, UpdateInfo};

use gpui::prelude::FluentBuilder;
use gpui::{
    App, AppContext, Bounds, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    PathPromptOptions, QuitMode, Render, StatefulInteractiveElement, Styled, TaskExt, Window,
    WindowBounds, WindowOptions, div, px, rgb, size,
};
use gpui_platform::application;
use ipc::{BackendHandle, ServerProfile};

#[derive(Clone, Copy, PartialEq, Eq)]
enum DirectoryTarget {
    Create,
    Import,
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
    backend: Option<BackendHandle>,
    connection: String,
    detail: String,
    server_count: usize,
    server_profiles: Vec<ServerProfile>,
    create_name_input: Entity<TextField>,
    create_directory_input: Entity<TextField>,
    import_name_input: Entity<TextField>,
    import_directory_input: Entity<TextField>,
    paper_versions: Vec<String>,
    paper_builds: Vec<PaperBuild>,
    paper_selected_version: Option<String>,
    paper_selected_build: Option<u64>,
    paper_version_menu_open: bool,
    created_server_directory: Option<String>,
    paper_loading: bool,
    paper_message: String,
    metadata_scanner: ServerMetadataScanner,
    detected_metadata: Option<ServerMetadata>,
    detected_metadata_directory: Option<String>,
    update_confirmed_stopped: bool,
    content_query: Entity<TextField>,
    content_world: Entity<TextField>,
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
    fn new(cx: &mut Context<Self>) -> Self {
        let (backend, connection, detail) = match BackendHandle::spawn() {
            Ok(handle) => (
                Some(handle),
                "Connecting…".to_string(),
                "Starting the Blood backend…".to_string(),
            ),
            Err(error) => (None, "Backend offline".to_string(), error),
        };
        let mut app = Self {
            page: Page::Dashboard,
            backend,
            connection,
            detail,
            server_count: 0,
            server_profiles: Vec::new(),
            create_name_input: cx.new(|cx| TextField::new("e.g. Survival", cx)),
            create_directory_input: cx.new(|cx| TextField::new("e.g. C:\\Minecraft\\Survival", cx)),
            import_name_input: cx.new(|cx| TextField::new("e.g. Survival", cx)),
            import_directory_input: cx.new(|cx| TextField::new("e.g. C:\\Minecraft\\Survival", cx)),
            paper_versions: Vec::new(),
            paper_builds: Vec::new(),
            paper_selected_version: None,
            paper_selected_build: None,
            paper_version_menu_open: false,
            created_server_directory: None,
            paper_loading: false,
            paper_message: String::new(),
            metadata_scanner: ServerMetadataScanner::default(),
            detected_metadata: None,
            detected_metadata_directory: None,
            update_confirmed_stopped: false,
            content_query: cx.new(|cx| TextField::new("Search Modrinth...", cx)),
            content_world: cx.new(|cx| TextField::with_value("World folder", "world", cx)),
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
        };
        if app.backend.is_some() {
            app.load_backend_state(cx);
        }
        app
    }

    fn load_backend_state(&mut self, cx: &mut Context<Self>) {
        let Some(backend) = self.backend.clone() else { return; };
        let task = cx.background_spawn(async move {
            let health = backend.health();
            let events = backend.poll_events();
            let servers = backend.servers();
            (health, events, servers)
        });
        cx.spawn(async move |this, cx| {
            let (health, events, servers) = task.await;
            let _ = this.update(cx, |app, cx| {
                match health {
                    Ok(status) => {
                        app.connection = format!("Connected · {status}");
                        let ready_event_received = events
                            .as_ref()
                            .map(|events| events.iter().any(|event| event.event == "system.ready"))
                            .unwrap_or(false);
                        match servers {
                            Ok(profiles) => {
                                app.detail = if ready_event_received {
                                    "Blood backend ready event received; server registry loaded.".to_string()
                                } else {
                                    "Blood backend connected and server registry loaded.".to_string()
                                };
                                app.server_count = profiles.len();
                                if app.content_server_directory.is_empty() {
                                    app.content_server_directory = profiles
                                        .first()
                                        .map(|profile| profile.directory.clone())
                                        .unwrap_or_default();
                                }
                                app.server_profiles = profiles;
                            }
                            Err(error) => app.detail = error,
                        }
                    }
                    Err(error) => {
                        app.connection = "Backend unavailable".to_string();
                        app.detail = error;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn open_page(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.paper_version_menu_open = false;
        cx.notify();
    }

    fn choose_directory(&mut self, target: DirectoryTarget, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Select a server folder".into()),
        });
        let (name_input, directory_input) = match target {
            DirectoryTarget::Create => (self.create_name_input.clone(), self.create_directory_input.clone()),
            DirectoryTarget::Import => (self.import_name_input.clone(), self.import_directory_input.clone()),
        };
        cx.spawn(async move |this, cx| {
            let result = receiver.await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(Ok(Some(paths))) => {
                        if let Some(path) = paths.first() {
                            let selected = path.display().to_string();
                            directory_input.update(cx, |field, cx| {
                                field.set_content(selected.clone(), cx);
                            });
                            if let Some(folder_name) = path.file_name() {
                                let folder_name = folder_name.to_string_lossy().to_string();
                                let name_is_empty = name_input.read(cx).content().trim().is_empty();
                                if name_is_empty {
                                    name_input.update(cx, |field, cx| {
                                        field.set_content(folder_name.clone(), cx);
                                    });
                                }
                            }
                            app.paper_message = format!("Selected folder: {}", path.display());
                        }
                    }
                    Ok(Ok(None)) => {}
                    Ok(Err(error)) => app.paper_message = format!("Folder selection failed: {error}"),
                    Err(_) => {
                        app.paper_message = "The folder picker closed unexpectedly.".to_string();
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn eula_target_directory(&self) -> Option<String> {
        if let Some(metadata) = self.detected_metadata.as_ref() {
            if !metadata.eula_accepted {
                if let Some(directory) = self.detected_metadata_directory.clone() {
                    return Some(directory);
                }
            }
        }
        if let Some(directory) = self.created_server_directory.as_ref() {
            return Some(directory.clone());
        }
        None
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

    fn refresh_servers(&mut self, cx: &mut Context<Self>) {
        let Some(backend) = self.backend.clone() else {
            self.detail = "Backend is offline. Build it with blood build bloodmc_backend.main -o target/bloodmc-backend.exe.".to_string();
            cx.notify();
            return;
        };
        let task = cx.background_spawn(async move { backend.servers() });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(profiles) => {
                        app.server_count = profiles.len();
                        app.server_profiles = profiles;
                        app.detail = "Server registry refreshed successfully.".to_string();
                    }
                    Err(error) => app.detail = error,
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn load_paper_versions(&mut self, cx: &mut Context<Self>) {
        if self.paper_loading {
            return;
        }
        self.paper_loading = true;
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
        self.paper_version_menu_open = false;
        self.paper_loading = true;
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
        let name = self.create_name_input.read(cx).content().trim().to_owned();
        let directory = self.create_directory_input.read(cx).content().trim().to_owned();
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
        let backend = self.backend.clone();
        let target_directory = directory.clone();
        let task_version = version.clone();
        let task_name = name.clone();
        let task = cx.background_spawn(async move {
            let api = PaperApi::new()?;
            let build = api.create_server_files(&task_version, build_id, std::path::Path::new(&target_directory))?;
            let registration = match backend {
                Some(backend) => backend.register_server(&task_name, &target_directory),
                None => Err("Paper files were installed, but the backend is offline; register this directory after reconnecting.".to_string()),
            };
            Ok::<_, String>((build, registration))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.paper_loading = false;
                match result {
                    Ok((build, registration)) => {
                        match registration {
                            Ok(profile) => {
                                if !app.server_profiles.iter().any(|existing| existing.id == profile.id) {
                                    app.server_profiles.push(profile);
                                }
                                app.server_count = app.server_profiles.len();
                                app.created_server_directory = Some(directory.clone());
                                app.detected_metadata = None;
                                app.detected_metadata_directory = None;
                                app.paper_message = format!(
                                    "Paper {} build {} installed and verified. eula.txt was created with eula=false.",
                                    version, build.id
                                );
                            }
                            Err(error) => {
                                app.created_server_directory = Some(directory.clone());
                                app.detected_metadata = None;
                                app.detected_metadata_directory = None;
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
        let name = self.import_name_input.read(cx).content().trim().to_owned();
        let directory = self.import_directory_input.read(cx).content().trim().to_owned();
        if name.is_empty() || directory.is_empty() {
            self.paper_message = "Enter a server name and an existing server directory.".to_string();
            cx.notify();
            return;
        }
        self.paper_loading = true;
        self.paper_message = "Scanning server directory and checking cached metadata...".to_string();
        let scanner = self.metadata_scanner.clone();
        let backend = self.backend.clone();
        let path = std::path::PathBuf::from(directory.clone());
        let task_name = name.clone();
        let task_directory = directory.clone();
        cx.notify();
        let task = cx.background_spawn(async move {
            let metadata = scanner.scan(&path)?;
            let registration = match backend {
                Some(backend) => Some(backend.register_server(&task_name, &task_directory)),
                None => None,
            };
            Ok::<_, String>((metadata, registration))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.paper_loading = false;
                match result {
                    Ok((metadata, registration)) => {
                        let summary = format!(
                            "{} · Minecraft {} · {} plugin JAR(s) · EULA {} · worlds: {}",
                            metadata.server_type,
                            metadata.minecraft_version.as_deref().unwrap_or("unknown"),
                            metadata.plugin_count,
                            if metadata.eula_accepted { "accepted" } else { "not accepted" },
                            if metadata.worlds.is_empty() { "none detected".to_string() } else { metadata.worlds.join(", ") }
                        );
                        app.created_server_directory = None;
                        app.detected_metadata = Some(metadata);
                        app.detected_metadata_directory = Some(directory.clone());
                        match registration {
                            Some(Ok(profile)) => {
                                if !app.server_profiles.iter().any(|existing| existing.id == profile.id) {
                                    app.server_profiles.push(profile);
                                }
                                app.server_count = app.server_profiles.len();
                                app.paper_message = format!("Existing server imported. {summary}");
                            }
                            Some(Err(error)) => {
                                app.paper_message = format!("Scan complete ({summary}), but import failed: {error}");
                            }
                            None => app.paper_message = format!("Scan complete ({summary}), but backend is offline."),
                        }
                    }
                    Err(error) => {
                        app.detected_metadata = None;
                        app.detected_metadata_directory = None;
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
        let Some(directory) = self.detected_metadata_directory.clone() else {
            self.paper_message = "Scan a Paper server before updating it.".to_string();
            cx.notify();
            return;
        };
        self.paper_loading = true;
        self.paper_message = format!("Downloading and verifying the latest stable Paper build for {version}...");
        self.update_confirmed_stopped = false;
        cx.notify();
        let task_path = std::path::PathBuf::from(directory);
        let scanner = self.metadata_scanner.clone();
        let task = cx.background_spawn(async move {
            let api = PaperApi::new()?;
            let build = api.update_server_jar(&version, installed_build, &jar_name, &task_path)?;
            scanner.invalidate(&task_path);
            let metadata = scanner.scan(&task_path).ok();
            Ok::<_, String>((build, metadata))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.paper_loading = false;
                match result {
                    Ok((build, metadata)) => {
                        app.detected_metadata = metadata;
                        app.paper_message = format!(
                            "Paper updated to build {}. The previous JAR was kept as a timestamped .bloodmc-backup file.",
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
        let Some(directory) = self.eula_target_directory() else {
            self.paper_message = "Create or scan a server before accepting its EULA.".to_string();
            cx.notify();
            return;
        };
        let eula_path = std::path::Path::new(&directory).join("eula.txt");
        let content = "# By changing the setting below to TRUE you are indicating your agreement to the EULA (https://aka.ms/MinecraftEULA).\neula=true\n";
        self.paper_message = match std::fs::write(&eula_path, content) {
            Ok(()) => {
                if let Some(metadata) = self.detected_metadata.as_mut() {
                    metadata.eula_accepted = true;
                }
                self.created_server_directory = None;
                self.metadata_scanner.invalidate(std::path::Path::new(&directory));
                "EULA acceptance saved. You confirmed that you agree to the Minecraft EULA.".to_string()
            }
            Err(error) => format!("Could not update eula.txt: {error}"),
        };
        cx.notify();
    }

    fn register_server(&mut self, cx: &mut Context<Self>) {
        let name = self.import_name_input.read(cx).content().trim().to_owned();
        let directory = self.import_directory_input.read(cx).content().trim().to_owned();
        if name.is_empty() || directory.is_empty() {
            self.detail = "Enter both a server name and a directory.".to_string();
            cx.notify();
            return;
        }

        let Some(backend) = self.backend.clone() else {
            self.detail = "Backend is offline. Start the Blood backend before registering servers.".to_string();
            cx.notify();
            return;
        };
        let task = cx.background_spawn(async move {
            let result = backend.register_server(&name, &directory);
            let events = backend.poll_events().unwrap_or_default();
            (result, events)
        });
        cx.spawn(async move |this, cx| {
            let (result, events) = task.await;
            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(profile) => {
                        if !app.server_profiles.iter().any(|existing| existing.id == profile.id) {
                            app.server_profiles.push(profile);
                        }
                        app.server_count = app.server_profiles.len();
                        app.import_name_input.update(cx, |field, cx| field.clear(cx));
                        app.import_directory_input.update(cx, |field, cx| field.clear(cx));
                        let registered_event_received = events
                            .iter()
                            .any(|event| event.event == "server.registered");
                        app.detail = if registered_event_received {
                            "server.registered event received. Profile saved; no server files were changed.".to_string()
                        } else {
                            "Server profile registered. No server files were changed.".to_string()
                        };
                    }
                    Err(error) => {
                        let event_message = events
                            .iter()
                            .find(|event| event.event == "system.error")
                            .and_then(|event| event.payload.get("message"))
                            .and_then(|message| message.as_str())
                            .map(str::to_owned);
                        app.detail = event_message.unwrap_or(error);
                    }
                }
                cx.notify();
            });
        })
        .detach();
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
        let query = self.content_query.read(cx).content().trim().to_owned();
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
        let world = self.content_world.read(cx).content().trim().to_owned();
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
        let create_name_input = self.create_name_input.clone();
        let create_directory_input = self.create_directory_input.clone();
        let import_name_input = self.import_name_input.clone();
        let import_directory_input = self.import_directory_input.clone();
        let paper_versions = self.paper_versions.clone();
        let paper_builds = self.paper_builds.clone();
        let paper_selected_version = self.paper_selected_version.clone();
        let paper_selected_build = self.paper_selected_build;
        let paper_version_menu_open = self.paper_version_menu_open;
        let eula_available = self.eula_target_directory().is_some();
        let paper_loading = self.paper_loading;
        let update_confirmed_stopped = self.update_confirmed_stopped;
        let paper_message = self.paper_message.clone();
        let detected_metadata = self.detected_metadata.clone();
        let content_query_input = self.content_query.clone();
        let content_world_input = self.content_world.clone();
        let content_query_empty = self.content_query.read(cx).content().trim().is_empty();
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
                                .on_click(cx.listener(|this, _, _, cx| this.refresh_servers(cx)))
                                .child("Refresh"))
                            .child(div().id("home-open-servers").px_3().py_2().bg(rgb(0xb9233e)).hover(|style| style.bg(rgb(0xc93650)))
                                .rounded_md().cursor_pointer().text_color(rgb(0xffffff)).text_sm()
                                .on_click(cx.listener(|this, _, _, cx| { this.open_page(Page::Servers, cx) }))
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
                                    .on_click(cx.listener(|this, _, _, cx| { this.open_page(Page::Servers, cx) }))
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
                                    .on_click(cx.listener(|this, _, _, cx| { this.open_page(Page::Plugins, cx) }))
                                    .child("Browse content")))
                            .child(div().flex_1().flex().flex_col().gap_1().p_3()
                                .bg(rgb(0x1d171b)).border_1().border_color(rgb(0x453039)).rounded_lg()
                                .child(div().text_sm().text_color(rgb(0xffffff)).child("Add a server"))
                                .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("Create a Paper server or import an existing one."))
                                .child(div().id("home-add-server").mt_2().px_3().py_2().bg(rgb(0x30252b))
                                    .rounded_md().cursor_pointer().text_sm().text_color(rgb(0xffffff))
                                    .on_click(cx.listener(|this, _, _, cx| { this.open_page(Page::Servers, cx) }))
                                    .child("Open server setup")))
                        )
                )
        } else if selected == Page::Servers {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .bg(rgb(0x1d171b))
                .border_1()
                .border_color(rgb(0x453039))
                .rounded_lg()
                .child(div().text_lg().text_color(rgb(0xf0f0f5)).child("Set up a server"))
                .child(div().text_sm().text_color(rgb(0x9296a8)).child("Create a new Paper server or import an existing server. Both flows have their own fields and do not interfere."))
                .child(
                    div().flex().flex_col().gap_3().p_4()
                        .bg(rgb(0x241a20)).border_1().border_color(rgb(0x50313b)).rounded_lg()
                        .child(div().text_base().text_color(rgb(0xffd5dc)).child("Create a new Paper server"))
                        .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("Downloads and verifies a Paper build into an empty target folder, writes eula.txt with eula=false, and registers the profile."))
                        .child(div().flex().flex_col().gap_1()
                            .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("SERVER NAME"))
                            .child(create_name_input.clone()))
                        .child(div().flex().items_end().gap_2()
                            .child(div().flex_1().flex().flex_col().gap_1()
                                .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("TARGET FOLDER"))
                                .child(create_directory_input.clone()))
                            .child(div().id("choose-create-directory").px_3().py_2().bg(rgb(0x39252d))
                                .hover(|style| style.bg(rgb(0x4a2f39)))
                                .rounded_md().cursor_pointer().text_sm().text_color(rgb(0xffffff))
                                .on_click(cx.listener(|this, _, _, cx| this.choose_directory(DirectoryTarget::Create, cx)))
                                .child("Choose folder…")))

                        .child(div().flex().items_center().gap_2()
                            .child(div().id("load-paper-versions").px_3().py_2().w(px(220.0))
                                .bg(rgb(0xa8213a)).hover(|style| style.bg(rgb(0xb52f43)))
                                .rounded_md().cursor_pointer().text_sm().text_color(rgb(0xffffff))
                                .on_click(cx.listener(|this, _, _, cx| this.load_paper_versions(cx)))
                                .child(if paper_loading { "Loading Paper data..." } else { "Load Paper versions" }))
                            .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("Official version list from fill.papermc.io")))
                        .child(div().flex().flex_col().gap_1().w(px(340.0))
                            .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("MINECRAFT VERSION"))
                            .child(
                                div().flex().flex_col().gap_1()
                                    .child(
                                        div().id("paper-version-dropdown").flex().items_center().justify_between()
                                            .px_3().py_2()
                                            .bg(rgb(0x292026))
                                            .border_1()
                                            .border_color(if paper_version_menu_open { rgb(0xd43b52) } else { rgb(0x383b4b) })
                                            .rounded_md().cursor_pointer().text_sm().text_color(rgb(0xffffff))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.paper_version_menu_open = !this.paper_version_menu_open;
                                                cx.notify();
                                            }))
                                            .child(paper_selected_version.clone().unwrap_or_else(|| "Select a version".to_string()))
                                            .child(div().text_xs().text_color(rgb(0xa6a9ba)).child(if paper_version_menu_open { "▲" } else { "▼" }))
                                    )
                                    .when(paper_version_menu_open, |this| {
                                        this.child(
                                            div().id("paper-version-menu").flex().flex_col().gap_1().p_2()
                                                .bg(rgb(0x1d171b)).border_1().border_color(rgb(0x453039)).rounded_md()
                                                .max_h(px(220.0)).overflow_y_scroll()
                                                .children(paper_versions.iter().map(|version| {
                                                    let version = version.clone();
                                                    let selected = paper_selected_version.as_deref() == Some(version.as_str());
                                                    let selected_version = version.clone();
                                                    div().id(format!("paper-version-{version}"))
                                                        .px_2().py_1().rounded_md().cursor_pointer().text_sm()
                                                        .bg(if selected { rgb(0x451b27) } else { rgb(0x1d171b) })
                                                        .hover(|style| style.bg(rgb(0x30252b)))
                                                        .text_color(rgb(0xd8d9e2))
                                                        .on_click(cx.listener(move |this, _, _, cx| {
                                                            this.load_paper_builds(selected_version.clone(), cx);
                                                        }))
                                                        .child(version)
                                                }))
                                                .when(paper_versions.is_empty(), |this| {
                                                    this.child(div().p_2().text_xs().text_color(rgb(0xa6a9ba)).child("No Paper versions loaded yet."))
                                                })
                                        )
                                    })
                            ))
                        .child(div().text_xs().text_color(rgb(0xa6a9ba)).child(
                            match (&paper_selected_version, paper_selected_build) {
                                (Some(version), Some(build)) => format!("Selected: Paper {version} · build {build}"),
                                (Some(version), None) => format!("Choose a Paper build for {version}"),
                                _ => "Select a Minecraft version to see its Paper builds.".to_string(),
                            }
                        ))
                        .child(
                            div().id("paper-build-list").flex().flex_col().gap_1()
                                .max_h(px(180.0)).overflow_y_scroll()
                                .children(paper_builds.iter().map(|build| {
                                    let build_id = build.id;
                                    let selected = paper_selected_build == Some(build_id);
                                    div().id(format!("paper-build-{build_id}"))
                                        .px_3().py_2().rounded_md().cursor_pointer().text_sm()
                                        .bg(if selected { rgb(0x451b27) } else { rgb(0x292026) })
                                        .hover(|style| style.bg(rgb(0x30252b)))
                                        .text_color(if build.channel.eq_ignore_ascii_case("STABLE") { rgb(0x8ed6a2) } else { rgb(0xe4c17a) })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.paper_selected_build = Some(build_id);
                                            this.paper_message = format!("Selected Paper build {build_id}.");
                                            cx.notify();
                                        }))
                                        .child(format!("Build {} · {}", build.id, build.channel))
                                }))
                        )
                        .child(div().id("create-paper-server").px_3().py_2().w(px(220.0))
                            .bg(rgb(0x26734b)).hover(|style| style.bg(rgb(0x318d5e)))
                            .rounded_md().cursor_pointer().text_color(rgb(0xffffff))
                            .on_click(cx.listener(|this, _, _, cx| this.create_paper_server(cx)))
                            .child(if paper_loading { "Creating server..." } else { "Create Paper server" }))
                        .child(div().text_xs().text_color(rgb(0x9296a8)).child("New servers start with eula=false. Read the Minecraft EULA before accepting it."))
                )
                .child(
                    div().flex().flex_col().gap_3().p_4()
                        .bg(rgb(0x1a1a22)).border_1().border_color(rgb(0x343445)).rounded_lg()
                        .child(div().text_base().text_color(rgb(0xffd5dc)).child("Import an existing server"))
                        .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("Scans the folder for Paper/Spigot/vanilla metadata, plugins and worlds, then registers a profile without changing server files."))
                        .child(div().flex().flex_col().gap_1()
                            .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("SERVER NAME"))
                            .child(import_name_input.clone()))
                        .child(div().flex().items_end().gap_2()
                            .child(div().flex_1().flex().flex_col().gap_1()
                                .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("EXISTING SERVER FOLDER"))
                                .child(import_directory_input.clone()))
                            .child(div().id("choose-import-directory").px_3().py_2().bg(rgb(0x39252d))
                                .hover(|style| style.bg(rgb(0x4a2f39)))
                                .rounded_md().cursor_pointer().text_sm().text_color(rgb(0xffffff))
                                .on_click(cx.listener(|this, _, _, cx| this.choose_directory(DirectoryTarget::Import, cx)))
                                .child("Choose folder…")))
                        .child(div().flex().items_center().gap_2()
                            .child(div().id("import-existing-server").px_3().py_2().w(px(220.0))
                                .bg(rgb(0xb9233e)).hover(|style| style.bg(rgb(0xb52f43)))
                                .rounded_md().cursor_pointer().text_color(rgb(0xffffff))
                                .on_click(cx.listener(|this, _, _, cx| this.import_existing_server(cx)))
                                .child(if paper_loading { "Scanning..." } else { "Scan & import server" }))
                            .child(div().id("register-server").px_3().py_2().w(px(210.0))
                                .bg(rgb(0x39252d)).hover(|style| style.bg(rgb(0x4a2f39)))
                                .rounded_md().cursor_pointer().text_color(rgb(0xffffff))
                                .on_click(cx.listener(|this, _, _, cx| this.register_server(cx)))
                                .child("Register profile only")))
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
                )
                .when(eula_available, |this| this.child(
                    div().flex().flex_col().gap_2().p_4()
                        .bg(rgb(0x24171b)).border_1().border_color(rgb(0x77303a)).rounded_md()
                        .child(div().text_sm().text_color(rgb(0xffd5dc)).child("Minecraft EULA"))
                        .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("Accepting writes eula=true to eula.txt of the created or scanned server."))
                        .child(div().id("accept-paper-eula").px_3().py_2().w(px(240.0))
                            .bg(rgb(0xb9233e)).hover(|style| style.bg(rgb(0xc93650)))
                            .rounded_md().cursor_pointer().text_color(rgb(0xffffff))
                            .on_click(cx.listener(|this, _, _, cx| this.accept_server_eula(cx)))
                            .child("I accept the Minecraft EULA"))
                ))
                .child(div().text_sm().text_color(rgb(0xa6a9ba)).child(paper_message.clone()))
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
                .child(div().flex().flex_col().gap_1()
                    .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("MODRINTH SEARCH"))
                    .child(content_query_input.clone()))
                .child(div().flex().flex_col().gap_1().w(px(320.0))
                    .child(div().text_xs().text_color(rgb(0xa6a9ba)).child("DATAPACK WORLD FOLDER"))
                    .child(content_world_input.clone()))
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
                            if content_query_empty { "Search Modrinth to discover compatible plugins or datapacks." } else { "No projects found yet. Try another search term or switch the content type." }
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
                    .on_click(cx.listener(|this, _, _, cx| { this.open_page(Page::Servers, cx) }))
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
                                    .on_click(cx.listener(|this, _, _, cx| { this.open_page(Page::Dashboard, cx) }))
                                    .child("Home"),
                            )
                            .child(
                                div().id("nav-servers").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Servers { rgb(0x451b27) } else { rgb(0x191216) })
                                    .text_color(if selected == Page::Servers { rgb(0xffd5dc) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.open_page(Page::Servers, cx) }))
                                    .child("Servers"),
                            )
                            .child(
                                div().id("nav-plugins").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Plugins { rgb(0x451b27) } else { rgb(0x191216) })
                                    .text_color(if selected == Page::Plugins { rgb(0xffd5dc) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.open_page(Page::Plugins, cx) }))
                                    .child("Content"),
                            )
                            .child(
                                div().id("nav-console").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Console { rgb(0x451b27) } else { rgb(0x191216) })
                                    .text_color(if selected == Page::Console { rgb(0xffd5dc) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.open_page(Page::Console, cx) }))
                                    .child("Console"),
                            )
                            .child(
                                div().id("nav-backups").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Backups { rgb(0x451b27) } else { rgb(0x191216) })
                                    .text_color(if selected == Page::Backups { rgb(0xffd5dc) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.open_page(Page::Backups, cx) }))
                                    .child("Backups"),
                            )
                            .child(
                                div().id("nav-settings").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Settings { rgb(0x451b27) } else { rgb(0x191216) })
                                    .text_color(if selected == Page::Settings { rgb(0xffd5dc) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.open_page(Page::Settings, cx) }))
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
                    .child(
                        div()
                            .id("page-scroll")
                            .flex_1()
                            .min_h(px(0.0))
                            .overflow_y_scroll()
                            .child(main_panel),
                    ),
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
            text_field::bind_keys(cx);
            let bounds = Bounds::centered(None, size(px(1120.0), px(720.0)), cx);
            let app = cx.new(|cx| BloodMcApp::new(cx));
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

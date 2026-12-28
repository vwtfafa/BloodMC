mod ipc;

use gpui::{
    App, AppContext, Bounds, Context, InteractiveElement, IntoElement, ParentElement, QuitMode,
    Render, StatefulInteractiveElement, Styled, TaskExt, Window, WindowBounds, WindowOptions, div,
    px, rgb, size,
};
use gpui_platform::application;
use ipc::BackendClient;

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
            Self::Dashboard => "Dashboard",
            Self::Servers => "Servers",
            Self::Plugins => "Plugins",
            Self::Console => "Console",
            Self::Backups => "Backups",
            Self::Settings => "Settings",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Dashboard => "Overview of your local Minecraft infrastructure.",
            Self::Servers => "Register and manage local Paper server profiles.",
            Self::Plugins => "Plugin discovery and updates will arrive in BMC-003.",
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
}

impl BloodMcApp {
    fn new() -> Self {
        match BackendClient::spawn() {
            Ok(mut backend) => match backend.health() {
                Ok(status) => Self {
                    page: Page::Dashboard,
                    backend: Some(backend),
                    connection: format!("Connected · {status}"),
                    detail: "Blood backend responded to system.health.".to_string(),
                    server_count: 0,
                },
                Err(error) => Self {
                    page: Page::Dashboard,
                    backend: None,
                    connection: "Backend unavailable".to_string(),
                    detail: error,
                    server_count: 0,
                },
            },
            Err(error) => Self {
                page: Page::Dashboard,
                backend: None,
                connection: "Backend offline".to_string(),
                detail: error,
                server_count: 0,
            },
        }
    }

    fn refresh_servers(&mut self) {
        match self.backend.as_mut() {
            Some(backend) => match backend.server_count() {
                Ok(count) => {
                    self.server_count = count;
                    self.detail = "Server registry refreshed successfully.".to_string();
                }
                Err(error) => self.detail = error,
            },
            None => {
                self.detail = "Backend is offline. Build it with blood build bloodmc_backend.main -o target/bloodmc-backend.exe.".to_string();
            }
        }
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

        let main_panel = if selected == Page::Dashboard {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .child(stat_card("Registered servers", server_count.to_string()))
                        .child(stat_card("Backend", if self.backend.is_some() { "Online" } else { "Offline" })),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_4()
                        .bg(rgb(0x191b25))
                        .border_1()
                        .border_color(rgb(0x303342))
                        .rounded_lg()
                        .child(div().text_lg().text_color(rgb(0xf0f0f5)).child("Backend connection"))
                        .child(div().text_sm().text_color(rgb(0xa6a9ba)).child(connection.clone()))
                        .child(div().text_sm().text_color(rgb(0x85899b)).child(detail))
                        .child(
                            div()
                                .id("refresh-servers")
                                .px_3()
                                .py_2()
                                .mt_2()
                                .w(px(150.0))
                                .bg(rgb(0x7657e8))
                                .hover(|style| style.bg(rgb(0x886cf0)))
                                .rounded_md()
                                .cursor_pointer()
                                .text_color(rgb(0xffffff))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.refresh_servers();
                                    cx.notify();
                                }))
                                .child("Refresh servers"),
                        ),
                )
        } else {
            div()
                .p_5()
                .bg(rgb(0x191b25))
                .border_1()
                .border_color(rgb(0x303342))
                .rounded_lg()
                .child(div().text_color(rgb(0xd8d9e2)).child(description))
        };

        div()
            .size_full()
            .flex()
            .bg(rgb(0x101116))
            .text_color(rgb(0xe8e8ee))
            .child(
                div()
                    .w(px(224.0))
                    .h_full()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .p_4()
                    .bg(rgb(0x171820))
                    .border_r_1()
                    .border_color(rgb(0x2b2d39))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().text_xl().text_color(rgb(0xffffff)).child("Blood"))
                            .child(div().text_xl().text_color(rgb(0x9a80ff)).child("MC")),
                    )
                    .child(div().text_xs().text_color(rgb(0x777b8e)).child("PAPER SERVER MANAGER"))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div().id("nav-dashboard").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Dashboard { rgb(0x30264f) } else { rgb(0x171820) })
                                    .text_color(if selected == Page::Dashboard { rgb(0xd5caff) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Dashboard; cx.notify(); }))
                                    .child("Dashboard"),
                            )
                            .child(
                                div().id("nav-servers").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Servers { rgb(0x30264f) } else { rgb(0x171820) })
                                    .text_color(if selected == Page::Servers { rgb(0xd5caff) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Servers; cx.notify(); }))
                                    .child("Servers"),
                            )
                            .child(
                                div().id("nav-plugins").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Plugins { rgb(0x30264f) } else { rgb(0x171820) })
                                    .text_color(if selected == Page::Plugins { rgb(0xd5caff) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Plugins; cx.notify(); }))
                                    .child("Plugins"),
                            )
                            .child(
                                div().id("nav-console").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Console { rgb(0x30264f) } else { rgb(0x171820) })
                                    .text_color(if selected == Page::Console { rgb(0xd5caff) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Console; cx.notify(); }))
                                    .child("Console"),
                            )
                            .child(
                                div().id("nav-backups").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Backups { rgb(0x30264f) } else { rgb(0x171820) })
                                    .text_color(if selected == Page::Backups { rgb(0xd5caff) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Backups; cx.notify(); }))
                                    .child("Backups"),
                            )
                            .child(
                                div().id("nav-settings").px_3().py_2().rounded_md()
                                    .bg(if selected == Page::Settings { rgb(0x30264f) } else { rgb(0x171820) })
                                    .text_color(if selected == Page::Settings { rgb(0xd5caff) } else { rgb(0xa1a4b3) })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| { this.page = Page::Settings; cx.notify(); }))
                                    .child("Settings"),
                            ),
                    )
                    .child(div().mt_auto().text_xs().text_color(rgb(0x696d7e)).child("BMC-001 · Bootstrap")),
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
                                    .bg(rgb(0x222431))
                                    .rounded_md()
                                    .text_sm()
                                    .text_color(rgb(0xb9aaff))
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
        .bg(rgb(0x191b25))
        .border_1()
        .border_color(rgb(0x303342))
        .rounded_lg()
        .child(div().text_sm().text_color(rgb(0x9296a8)).child(label))
        .child(div().text_2xl().text_color(rgb(0xffffff)).child(value))
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1120.0), px(720.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| BloodMcApp::new()),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

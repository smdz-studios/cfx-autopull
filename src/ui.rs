use crate::{config::{self, Config, Repository, StoredCredential}, credentials, deploy::Mode, i18n::Language};
use eframe::egui;
use std::{collections::VecDeque, time::{Duration, Instant}};

trait Tooltip {
    fn help(self, enabled: bool, text: &str) -> Self;
    fn disabled_help(self, enabled: bool, text: &str) -> Self;
}

impl Tooltip for egui::Response {
    fn help(self, enabled: bool, text: &str) -> Self {
        if enabled { self.on_hover_text(text) } else { self }
    }

    fn disabled_help(self, enabled: bool, text: &str) -> Self {
        if enabled { self.on_disabled_hover_text(text) } else { self }
    }
}

fn credit_link(ui: &mut egui::Ui, icon: egui::ImageSource<'static>, name: &str, description: &str, url: &str) {
    egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(9)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            let color = ui.visuals().text_color();
            ui.add(egui::Image::new(icon).fit_to_exact_size(egui::vec2(20.0, 20.0)).tint(color));
            ui.vertical(|ui| {
                ui.hyperlink_to(name, url);
                ui.small(description);
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let image = egui::Image::new(egui::include_image!("../assets/icons/external.svg"))
                    .fit_to_exact_size(egui::vec2(14.0, 14.0)).tint(color);
                if ui.add(egui::ImageButton::new(image).frame(false)).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                }
            });
        });
    });
}

pub struct App {
    config: Config,
    password: String,
    saved_config: Config,
    saved_password: String,
    save_at: Option<Instant>,
    save_blocked: bool,
    credential_unavailable: bool,
    credits_open: bool,
    settings_open: bool,
    settings_page: usize,
    tutorial: Option<crate::tutorial::Tutorial>,
    runtime: crate::runtime::Runtime,
    minimize_on_launch: bool,
    exiting: bool,
    exit_prompt: bool,
    exit_skip: bool,
    settings_animation: Instant,
    config_location: String,
    opening: Option<Instant>,
    logs: VecDeque<crate::log_view::Entry>,
    log_filter: &'static str,
    log_search: String,
    discovery: Option<std::sync::mpsc::Receiver<Vec<Repository>>>,
    discovered: Vec<Repository>,
    discovery_open: bool,
    health: crate::health::Health,
    health_log: crate::log_view::HealthLog,
    updates: crate::updates::Checker,
    tray: Option<crate::tray::Tray>,
    hidden: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (config, error) = match config::load() {
            Ok(config) => (config, None),
            Err(error) => (Config::default(), Some(error)),
        };
        cc.egui_ctx.set_visuals(if config.dark { egui::Visuals::dark() } else { egui::Visuals::light() });
        let mut password = String::new();
        let mut credential_error = None;
        if let Some(secret) = &config.credential {
            if secret.endpoint == config.endpoint {
                match credentials::unprotect(&secret.encrypted) {
                    Ok(value) => password = value,
                    Err(e) => credential_error = Some(e),
                }
            } else {
                credential_error = Some("Saved credential does not match server endpoint".into());
            }
        }
        let mut config = config;
        if credential_error.is_some() { config.automatic = false; }
        let minimize_on_launch = crate::startup::launched_by_windows() && config.start_with_windows && config.start_minimized;
        let runtime = crate::runtime::Runtime::new(config.clone(), password.clone(), cc.egui_ctx.clone());
        let (tray, tray_error) = match crate::tray::Tray::new(&cc.egui_ctx, config.language) { Ok(tray) => (Some(tray), None), Err(e) => (None, Some(e)) };
        let tutorial = (!config.tutorial_seen && error.is_none()).then(crate::tutorial::Tutorial::new);
        let mut app = Self {
            saved_config: config.clone(), saved_password: password.clone(),
            config, password, save_at: None, save_blocked: error.is_some(),
            credential_unavailable: credential_error.is_some(), credits_open: false, settings_open: false, settings_page: 0, tutorial,
            runtime, minimize_on_launch, exiting: false, exit_prompt: false, exit_skip: false, settings_animation: Instant::now(), config_location: config::path().map(|p| p.display().to_string()).unwrap_or_default(), opening: None, logs: VecDeque::new(), log_filter: "All", log_search: String::new(), discovery: None, discovered: Vec::new(), discovery_open: false, health: crate::health::Health::new(), health_log: crate::log_view::HealthLog::default(), updates: crate::updates::Checker::new(), tray, hidden: false,
        };
        let language = app.config.language;
        let t = |key| language.text(key);
        app.log(format!("[INFO] CFX AutoPull v{} | Windows x64 | SMDZ Studios", env!("CARGO_PKG_VERSION")));
        app.log(format!("[INFO] {}", t("startup.begin")));
        if error.is_none() { app.log(format!("[OK] {}", t("startup.config"))); }
        if let Some(e) = error {
            app.log(format!("[ERROR] Configuration: {e}. Automatic saving is disabled to protect the existing file. Use Save settings to replace it explicitly."));
        }
        if let Some(e) = credential_error {
            app.config.automatic = false;
            app.log(format!("[WARN] {e}. Enter the password again; monitoring is paused."));
        }
        if let Some(e) = tray_error { app.log(format!("[WARN] Tray unavailable; using taskbar: {e}")); }
        let git_available = crate::git::executable().is_ok();
        app.log(format!("[{}] Git: {}", if git_available { "OK" } else { "WARN" }, t(if git_available { "startup.git_found" } else { "startup.git_missing" })));
        app.log(format!("[INFO] {}: {} | {}: {} | {}: {}", t("Repositories"), app.config.repositories.len(), t("Monitor"), app.config.repositories.iter().filter(|repo| repo.enabled).count(), t("Auto deploy"), app.config.repositories.iter().filter(|repo| repo.enabled && repo.deploy).count()));
        app.log(format!("[INFO] {}: {} | {}: {}", t("Automatic sync"), t(if app.config.automatic { "Enabled" } else { "Disabled" }), t("Interval (seconds)"), app.config.interval.clamp(5, 3600)));
        app.log(format!("[INFO] {}: {} | {}: {}", t("Start with Windows"), t(if app.config.start_with_windows { "Enabled" } else { "Disabled" }), t("Start minimized"), t(if app.config.start_with_windows && app.config.start_minimized { "Enabled" } else { "Disabled" })));
        app.health.retry(&app.config.endpoint, &app.password);
        app.log(format!("[INFO] {}", t("startup.ready")));
        app
    }

    fn log(&mut self, message: String) {
        if self.logs.len() >= 500 { self.logs.pop_front(); }
        self.logs.push_back(crate::log_view::Entry::new(message));
    }

    fn save_settings(&mut self, explicit: bool) {
        if self.save_blocked && !explicit { return; }
        let mut config = self.config.clone();
        let credential_changed = self.password != self.saved_password
            || config.endpoint != self.saved_config.endpoint;
        if credential_changed || (explicit && self.credential_unavailable) {
            config.credential = if self.password.is_empty() {
                None
            } else {
                match credentials::protect(&self.password) {
                    Ok(encrypted) => Some(StoredCredential { endpoint: config.endpoint.clone(), encrypted }),
                    Err(e) => {
                        self.log(format!("[ERROR] Credential not saved: {e}"));
                        self.save_at = Some(Instant::now() + Duration::from_secs(5));
                        return;
                    }
                }
            };
        }
        match config::save(&config) {
            Ok(()) => {
                self.config = config.clone();
                self.saved_config = config;
                self.saved_password.clone_from(&self.password);
                if credential_changed || explicit { self.credential_unavailable = false; }
                self.save_blocked = false;
                self.save_at = None;
                if explicit { self.log("[OK] Settings saved".into()); }
            }
            Err(e) => {
                self.log(format!("[ERROR] Save failed: {e}"));
                self.save_at = Some(Instant::now() + Duration::from_secs(5));
            }
        }
    }

    fn update_health(&mut self, ctx: &egui::Context) {
        self.health.update(ctx, &self.config.endpoint, &self.password, self.runtime.busy());
        if let Some(message) = self.health_log.observe(self.health.status, self.health.detail, self.config.language) {
            self.log(message);
        }
    }

    fn request_exit(&mut self, ctx: &egui::Context) {
        self.tutorial = None;
        if self.config.confirm_exit {
            self.exit_prompt = true;
            self.exit_skip = false;
        } else {
            self.finish_exit(ctx);
        }
        ctx.request_repaint();
    }

    fn finish_exit(&mut self, ctx: &egui::Context) {
        if self.config != self.saved_config || self.password != self.saved_password || self.save_at.is_some() {
            self.save_settings(false);
        }
        if self.save_at.is_none() {
            self.runtime.begin_shutdown();
            self.exiting = true;
            self.exit_prompt = false;
            ctx.request_repaint();
        }
    }

    fn change_config_folder(&mut self) {
        if self.save_blocked { return; }
        if let Some(folder) = crate::desktop::pick_folder() {
            self.save_settings(false);
            if self.save_at.is_some() { return; }
            match config::relocate(&folder, &self.saved_config) {
                Ok(()) => {
                    self.config_location = config::path().map(|p| p.display().to_string()).unwrap_or_default();
                    self.log(format!("[OK] {}", self.config.language.text("Configuration folder changed")));
                }
                Err(e) => self.log(format!("[ERROR] {}: {e}", self.config.language.text("Could not change configuration folder"))),
            }
        }
    }

    fn hide_window(&mut self, ctx: &egui::Context) {
        if self.tray.is_some() {
            self.hidden = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
    }

    fn remember_window(&mut self, ctx: &egui::Context) {
        if self.hidden { return; }
        ctx.input(|input| {
            let viewport = input.viewport();
            if viewport.minimized.unwrap_or(false) { return; }
            self.config.window_maximized = viewport.maximized.unwrap_or(false);
            if !self.config.window_maximized {
                if let Some(rect) = viewport.inner_rect {
                    if rect.width() >= 760.0 && rect.height() >= 540.0 {
                        self.config.window_size = Some([rect.width().round() as i32, rect.height().round() as i32]);
                    }
                }
                if let Some(rect) = viewport.outer_rect {
                    self.config.window_position = Some([rect.min.x.round() as i32, rect.min.y.round() as i32]);
                }
            }
        });
    }

    fn poll(&mut self) {
        for entry in self.runtime.drain() {
            if self.logs.len() >= 500 { self.logs.pop_front(); }
            self.logs.push_back(entry);
        }
    }

}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll();
        let actions = self.tray.as_ref().map(|tray| tray.drain()).unwrap_or_default();
        for action in actions {
            self.hidden = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            match action {
                crate::tray::Action::Open => {},
                crate::tray::Action::Sync => { self.runtime.request(Mode::Sync); },
                crate::tray::Action::Toggle => {
                    self.config.automatic = !self.config.automatic;
                    self.runtime.configure(&self.config, &self.password);
                    self.save_settings(false);
                },
                crate::tray::Action::Exit => {
                    self.request_exit(ctx);
                },
            }
        }
        if self.exiting {
            if self.runtime.busy() {
                if ctx.input(|i| i.viewport().close_requested()) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                }
                ctx.request_repaint_after(Duration::from_millis(250));
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            return;
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if self.save_at.is_some() { self.save_settings(false); }
            self.settings_open = false;
            self.credits_open = false;
            self.exit_prompt = false;
            self.remember_window(ctx);
            if self.config != self.saved_config || self.password != self.saved_password { self.save_settings(false); }
            self.hide_window(ctx);
            return;
        }
        self.update_health(ctx);
        if self.minimize_on_launch {
            self.minimize_on_launch = false;
            self.hide_window(ctx);
            return;
        } else if self.opening.is_none() {
            self.opening = Some(Instant::now());
        }
        if self.hidden && ctx.input(|i| i.focused) { self.hidden = false; }
        if self.hidden || ctx.input(|i| i.viewport().minimized.unwrap_or(false)) {
            if self.save_at.is_some() { self.save_settings(false); }
            return;
        }

        let previous_config = self.config.clone();
        self.remember_window(ctx);
        let previous_password = self.password.clone();
        let language = self.config.language;
        let show_tooltips = self.config.show_tooltips;
        let t = |key: &'static str| language.text(key);
        let busy = self.runtime.busy();
        self.updates.update(ctx, self.config.check_updates);
        let mut action = None;
        let mut targets = [None; crate::tutorial::STEPS];
        if self.tutorial.is_some() {
            ctx.memory_mut(|mem| mem.set_modal_layer(egui::Modal::default_area(egui::Id::new(crate::tutorial::ID)).layer()));
        }
        let mut desktop_error = None;
        let reports = self.runtime.reports();
        let mut discover = None;
        if let Some(rx) = &self.discovery {
            match rx.try_recv() {
                Ok(items) => { self.discovered = items; self.discovery = None; ctx.request_repaint(); },
                Err(std::sync::mpsc::TryRecvError::Disconnected) => { self.discovery = None; },
                Err(std::sync::mpsc::TryRecvError::Empty) => {},
            }
        }
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.heading("CFX AutoPull");
                ui.label(format!("v{}", env!("CARGO_PKG_VERSION")));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let icon = egui::Image::new(egui::include_image!("../assets/icons/settings.svg"))
                        .fit_to_exact_size(egui::vec2(20.0, 20.0))
                        .tint(ui.visuals().text_color());
                    let settings = ui.add(egui::ImageButton::new(icon)).help(show_tooltips, t("tip.settings"));
                    targets[7] = Some(settings.rect);
                    if settings.clicked() {
                        self.settings_animation = Instant::now();
                        self.settings_open = !self.settings_open;
                        self.credits_open = false;
                    }
                    if let crate::updates::Status::Available(version) = &self.updates.status {
                        ui.hyperlink_to(format!("{} v{}", t("Update available"), version), crate::updates::RELEASE_PAGE);
                    }
                });
            });
            ui.label("Push, Pull, Test. | FiveM & RedM");
            ui.add_space(8.0);
        });

        let activity_panel = egui::TopBottomPanel::bottom("activity").resizable(true).default_height(180.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(t("Activity"));
                if ui.button(t("Clear")).help(show_tooltips, t("tip.clear")).clicked() { self.logs.clear(); }
                if ui.button(t("Copy logs")).help(show_tooltips, t("Copy all retained activity messages")).clicked() { ctx.copy_text(self.logs.iter().map(|e| e.display()).collect::<Vec<_>>().join("\n")); }
                if ui.button(t("Export logs")).help(show_tooltips, t("Save all retained activity messages as a text file")).clicked() {
                    if let Err(e) = crate::desktop::save_log(&self.logs.iter().map(|e| e.display()).collect::<Vec<_>>().join("\n")) { self.log(format!("[ERROR] {e}")); }
                }
            });
            ui.horizontal_wrapped(|ui| {
                for filter in ["All", "INFO", "OK", "GIT", "RCON", "WARN", "ERROR"] {
                    ui.selectable_value(&mut self.log_filter, filter, t(filter));
                }
                ui.add(egui::TextEdit::singleline(&mut self.log_search).hint_text(t("Search logs")).desired_width(150.0));
                ui.checkbox(&mut self.config.quiet_logs, t("Hide idle logs")).help(show_tooltips, t("Skip routine automatic checks in the activity log"));
            });
            ui.scope(|ui| {
                ui.spacing_mut().scroll.floating = false;
                egui::ScrollArea::vertical().id_salt("activity_scroll")
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .animated(false)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        let search = self.log_search.to_lowercase();
                        for entry in &self.logs {
                            if self.log_filter != "All" && crate::log_view::tag(&entry.message).map(|(tag, _)| tag.trim_matches(&['[', ']'][..])) != Some(self.log_filter) { continue; }
                            if !search.is_empty() && !entry.message.to_lowercase().contains(&search) && !entry.time.contains(&search) { continue; }
                            crate::log_view::show(ui, entry);
                        }
                    });
            });
        });

        targets[5] = Some(activity_panel.response.rect);
        egui::CentralPanel::default().show(ctx, |ui| {
            let sync_row = ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut self.config.automatic, t("Automatic sync")).help(show_tooltips, t("tip.automatic"));
                if ui.add_enabled(!busy, egui::Button::new(t("Sync now"))).help(show_tooltips, t("tip.sync")).disabled_help(show_tooltips, t("tip.sync")).clicked() { action = Some(Mode::Sync); }
                ui.label(if busy { t("Working...") } else if self.config.automatic && self.runtime.offline() { t("Waiting for network") } else if self.config.automatic { t("Monitoring") } else { t("Paused") });
                ui.separator();
                ui.add_enabled_ui(!busy, |ui| {
                    ui.label(t("Interval (seconds)")).help(show_tooltips, t("tip.interval"));
                    ui.add(egui::DragValue::new(&mut self.config.interval).range(5..=3600)).help(show_tooltips, t("tip.interval"));
                    if ui.button(t("Save settings")).help(show_tooltips, t("tip.save")).clicked() {
                        self.save_settings(true);
                    }
                });
            });
            targets[4] = Some(sync_row.response.rect);
            ui.add_space(4.0);
            let stats = self.runtime.statistics();
            let stats_panel = egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(7)).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(t("Session statistics"));
                    for (key, value, help, color) in [
                        ("Synchronizations", stats.synchronized, "stats.sync", ui.visuals().text_color()),
                        ("Resources updated", stats.updated, "stats.updated", ui.visuals().text_color()),
                        ("RCON replies", stats.deployed, "stats.deployed", ui.visuals().text_color()),
                        ("Errors", stats.errors, "stats.errors", if stats.errors > 0 { ui.visuals().error_fg_color } else { ui.visuals().text_color() }),
                    ] {
                        ui.separator();
                        ui.label(format!("{}:", t(key))).help(show_tooltips, t(help));
                        ui.colored_label(color, egui::RichText::new(value.to_string()).strong()).help(show_tooltips, t(help));
                    }
                });
            });
            targets[6] = Some(stats_panel.response.rect);
            ui.separator();
            ui.add_enabled_ui(!busy, |ui| {
                let server_group = ui.scope(|ui| {
                ui.horizontal(|ui| {
                    ui.heading(t("Development server"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let status = self.health.status;
                        let color = match status {
                            crate::health::Status::Connected => egui::Color32::from_rgb(34, 197, 94),
                            crate::health::Status::Disconnected | crate::health::Status::InvalidConfiguration | crate::health::Status::AuthenticationRejected | crate::health::Status::ServerDisabled => egui::Color32::from_rgb(239, 68, 68),
                            crate::health::Status::Checking => egui::Color32::from_rgb(234, 179, 8),
                            crate::health::Status::Unconfigured | crate::health::Status::Unverified => ui.visuals().weak_text_color(),
                        };
                        ui.label(t(status.label())).help(show_tooltips, t(self.health.detail.unwrap_or("RCON status shows the last test. Use Test RCON to check again.")));
                        let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                        ui.painter().circle_filled(rect.center(), 4.0, color);
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(t("RCON endpoint")).help(show_tooltips, t("tip.endpoint"));
                    if ui.text_edit_singleline(&mut self.config.endpoint).help(show_tooltips, t("tip.endpoint")).changed() {
                        self.password.clear();
                        self.config.credential = None;
                        self.credential_unavailable = false;
                    }
                    ui.label(t("Password")).help(show_tooltips, t("tip.password"));
                    ui.add(egui::TextEdit::singleline(&mut self.password).password(true)).help(show_tooltips, t("tip.password"));
                    if ui.add_enabled(!busy && self.health.status != crate::health::Status::Checking, egui::Button::new(t("Test RCON"))).help(show_tooltips, t("tip.test")).clicked() {
                        self.health.retry(&self.config.endpoint, &self.password);
                        ctx.request_repaint();
                    }
                });
                if let Some(detail) = self.health.detail {
                    ui.colored_label(ui.visuals().warn_fg_color, t(detail));
                }
                ui.small(t("Settings are saved automatically. RCON passwords are protected by Windows DPAPI. Use localhost or a private network."));

                });
                targets[1] = Some(server_group.response.rect);
                ui.separator();
                let repo_header = ui.horizontal(|ui| {
                    ui.heading(t("Repositories"));
                    if ui.button(t("+ Add repository")).help(show_tooltips, t("tip.add")).clicked() { self.config.repositories.push(Repository::default()); }
                    if ui.button(t("Discover repositories")).help(show_tooltips, t("Search local Git folders")).clicked() { self.discovery_open = true; if self.discovery.is_none() { discover = Some(None); } }
                });
                targets[2] = Some(repo_header.response.rect);
                targets[3] = targets[2];
                let mut remove = None;
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (i, repo) in self.config.repositories.iter_mut().enumerate() {
                        ui.push_id(i, |ui| {
                            egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    ui.strong(if repo.resource.is_empty() { t("Repository") } else { &repo.resource });
                                    ui.small(&repo.branch);
                                    if busy { ui.small(t("Working...")); }
                                    if let Some(report) = reports.get(&repo.path) {
                                        let color = if report.state == "Check activity" { ui.visuals().warn_fg_color } else { egui::Color32::from_rgb(34, 160, 85) };
                                        ui.colored_label(color, t(report.state));
                                    } else { ui.small(t("Not checked")); }
                                });
                                if let Some(report) = reports.get(&repo.path) {
                                    ui.horizontal_wrapped(|ui| { ui.monospace(&report.commit); ui.label(&report.subject); });
                                    ui.small(format!("{}: {}", t("Last check"), report.checked));
                                }
                                ui.horizontal_wrapped(|ui| {
                                    ui.checkbox(&mut repo.enabled, t("Monitor")).help(show_tooltips, t("tip.monitor"));
                                    let deploy = ui.checkbox(&mut repo.deploy, t("Auto deploy")).help(show_tooltips, t("tip.deploy"));
                                    if i == 0 && deploy.rect.intersects(ui.clip_rect()) { targets[3] = Some(deploy.rect.intersect(ui.clip_rect())); }
                                    if ui.button(t("Sync resource")).help(show_tooltips, t("tip.one")).clicked() { action = Some(Mode::SyncOne(i)); }
                                    if ui.button("GitHub Desktop").help(show_tooltips, t("Open in GitHub Desktop")).clicked() { if let Err(e) = crate::desktop::open_repository(std::path::Path::new(&repo.path)) { desktop_error = Some(e); } }
                                });
                                egui::CollapsingHeader::new(t("Repository settings")).default_open(repo.path.is_empty()).show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(t("Local root")).help(show_tooltips, t("tip.root"));
                                        if ui.button(t("Browse")).clicked() {
                                            if let Some(path) = crate::desktop::pick_folder() {
                                                repo.path = path.to_string_lossy().into_owned();
                                                if repo.resource.is_empty() { repo.resource = path.file_name().unwrap_or_default().to_string_lossy().into_owned(); }
                                            }
                                        }
                                        ui.add(egui::TextEdit::singleline(&mut repo.path).desired_width(f32::INFINITY)).help(show_tooltips, t("tip.root"));
                                    });
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(t("Branch")).help(show_tooltips, t("tip.branch"));
                                        ui.text_edit_singleline(&mut repo.branch).help(show_tooltips, t("tip.branch"));
                                        ui.label(t("Resource")).help(show_tooltips, t("tip.resource"));
                                        ui.text_edit_singleline(&mut repo.resource).help(show_tooltips, t("tip.resource"));
                                        if ui.button(t("Remove")).help(show_tooltips, t("tip.remove")).clicked() { remove = Some(i); }
                                    });
                                });
                            });
                        });
                        ui.add_space(5.0);
                    }
                });
                if let Some(i) = remove {
                    self.config.repositories.remove(i);
                    action = None;
                }
            });
        });
        if let Some(e) = desktop_error { self.log(format!("[ERROR] {e}")); }
        if self.discovery_open {
            let mut open = self.discovery_open;
            egui::Window::new(t("Discover repositories")).open(&mut open).default_width(620.0).show(ctx, |ui| {
                ui.label(t("Search local Git folders"));
                ui.horizontal(|ui| {
                    if ui.add_enabled(self.discovery.is_none(), egui::Button::new(t("Scan default folders"))).clicked() { discover = Some(None); }
                    if ui.add_enabled(self.discovery.is_none(), egui::Button::new(t("Browse"))).clicked() {
                        if let Some(path) = crate::desktop::pick_folder() { discover = Some(Some(path)); }
                    }
                    if self.discovery.is_some() { ui.spinner(); } else if self.discovered.is_empty() { ui.small(t("No repositories found")); }
                });
                egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                    for repo in &self.discovered {
                        ui.horizontal_wrapped(|ui| {
                            let exists = self.config.repositories.iter().any(|r| r.path.eq_ignore_ascii_case(&repo.path));
                            if ui.add_enabled(!exists && !busy, egui::Button::new(t("Add"))).clicked() { self.config.repositories.push(repo.clone()); }
                            ui.strong(&repo.resource);
                            ui.small(&repo.branch);
                            ui.small(&repo.path);
                        });
                    }
                });
            });
            self.discovery_open = open;
        }
        if let Some(root) = discover {
            let (tx, rx) = std::sync::mpsc::channel();
            let repaint = ctx.clone();
            self.discovery = Some(rx);
            self.discovered.clear();
            std::thread::spawn(move || { let _ = tx.send(crate::desktop::discover(root)); repaint.request_repaint(); });
        }
        if self.settings_open {
            let mut open = self.settings_open;
            let mut show_credits = false;
            let mut repeat_tutorial = false;
            let mut exit = false;
            let mut minimize = false;
            let mut choose_folder = false;
            let previous_page = self.settings_page;
            let pages = ["General", "Appearance", "Windows startup", "Activity", "Updates", "Help & about"];
            egui::Window::new(t("Settings"))
                .id(egui::Id::new("settings_window"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(620.0)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_width((ctx.screen_rect().width() - 70.0).clamp(380.0, 620.0));
                    ui.horizontal_wrapped(|ui| {
                        for (index, key) in pages.iter().enumerate() {
                            if ui.selectable_value(&mut self.settings_page, index, t(key)).changed() { self.settings_animation = Instant::now(); }
                        }
                    });
                    ui.separator();
                    egui::ScrollArea::vertical().id_salt("settings_content").max_height((ctx.screen_rect().height() - 145.0).max(220.0)).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.add_space(8.0);
                        let elapsed = self.settings_animation.elapsed().as_secs_f32();
                        if elapsed < 0.18 { ui.multiply_opacity(0.65 + 0.35 * (elapsed / 0.18)); ctx.request_repaint_after(Duration::from_millis(16)); }
                        ui.heading(t(pages[self.settings_page.min(pages.len() - 1)]));
                        ui.add_space(8.0);
                        match self.settings_page {
                            0 => {
                                ui.strong(t("Language"));
                                ui.small(t("Choose your preferred language"));
                                ui.horizontal(|ui| {
                                    ui.add(egui::Image::new(crate::icons::flag(self.config.language)).fit_to_exact_size(egui::vec2(24.0, 16.0)));
                                    egui::ComboBox::from_id_salt("settings_language").selected_text(self.config.language.name()).show_ui(ui, |ui| {
                                        for option in Language::ALL {
                                            ui.horizontal(|ui| {
                                                ui.add(egui::Image::new(crate::icons::flag(option)).fit_to_exact_size(egui::vec2(24.0, 16.0)));
                                                ui.selectable_value(&mut self.config.language, option, option.name());
                                            });
                                        }
                                    }).response.help(show_tooltips, t("tip.language"));
                                });
                                ui.add_space(12.0);
                                ui.separator();
                                ui.checkbox(&mut self.config.show_tooltips, t("Show tooltips")).help(show_tooltips, t("tip.tooltips"));
                                ui.small(t("tip.tooltips"));
                                ui.add_space(12.0);
                                ui.separator();
                                ui.strong(t("Configuration folder"));
                                ui.label(egui::RichText::new(&self.config_location).monospace().small());
                                ui.small(t("config.folder_help"));
                                if ui.add_enabled(!self.save_blocked, egui::Button::new(t("Change folder"))).help(show_tooltips, t("config.folder_help")).clicked() { choose_folder = true; }
                                ui.add_space(10.0);
                                ui.checkbox(&mut self.config.confirm_exit, t("Confirm before exiting"));
                            },
                            1 => {
                                if ui.checkbox(&mut self.config.dark, t("Dark mode")).help(show_tooltips, t("tip.theme")).changed() {
                                    ctx.set_visuals(if self.config.dark { egui::Visuals::dark() } else { egui::Visuals::light() });
                                }
                                ui.small(t("tip.theme"));
                            },
                            2 => {
                                let mut launch = self.config.start_with_windows;
                                if ui.add_enabled(!self.save_blocked, egui::Checkbox::new(&mut launch, t("Start with Windows"))).help(show_tooltips, t("tip.startup")).disabled_help(show_tooltips, t("tip.startup")).changed() {
                                    match crate::startup::set_enabled(launch) {
                                        Ok(()) => {
                                            self.config.start_with_windows = launch;
                                            if !launch { self.config.start_minimized = false; }
                                        }
                                        Err(e) => self.log(format!("[ERROR] Windows startup: {e}")),
                                    }
                                }
                                ui.small(t("tip.startup"));
                                ui.add_space(8.0);
                                ui.add_enabled_ui(self.config.start_with_windows && !self.save_blocked, |ui| {
                                    ui.checkbox(&mut self.config.start_minimized, t("Start minimized")).help(show_tooltips, t("tip.minimize")).disabled_help(show_tooltips, t("tip.minimize"));
                                    ui.small(t("Automatic sync continues when minimized if enabled."));
                                });
                                ui.add_space(10.0);
                                ui.separator();
                                ui.small(t("Closing the window hides the application in the notification area."));
                            },
                            3 => {
                                ui.checkbox(&mut self.config.quiet_logs, t("Hide idle logs")).help(show_tooltips, t("Skip routine automatic checks in the activity log"));
                                ui.small(t("Skip routine automatic checks in the activity log"));
                            },
                            4 => {
                                ui.label(format!("{} {}", t("Version"), env!("CARGO_PKG_VERSION")));
                                ui.checkbox(&mut self.config.check_updates, t("Check for updates automatically")).help(show_tooltips, t("tip.updates"));
                                ui.small(t("tip.updates"));
                                ui.add_space(10.0);
                                ui.horizontal_wrapped(|ui| {
                                    if ui.add_enabled(!matches!(&self.updates.status, crate::updates::Status::Checking), egui::Button::new(t("Check for updates"))).help(show_tooltips, t("tip.update_now")).clicked() { self.updates.check(ctx); }
                                    match &self.updates.status {
                                        crate::updates::Status::Idle => {},
                                        crate::updates::Status::Checking => { ui.label(t("Checking for updates")); },
                                        crate::updates::Status::Current => { ui.label(t("No update available")); },
                                        crate::updates::Status::Available(version) => { ui.hyperlink_to(format!("{} v{}", t("Update available"), version), crate::updates::RELEASE_PAGE); },
                                        crate::updates::Status::Failed => { ui.colored_label(ui.visuals().warn_fg_color, t("Could not check for updates")); },
                                    }
                                });
                            },
                            _ => {
                                ui.strong(t("Guided tutorial"));
                                ui.small(t("tour.replay"));
                                if ui.button(t("Repeat tutorial")).help(show_tooltips, t("tour.replay")).clicked() { repeat_tutorial = true; }
                                ui.add_space(12.0);
                                ui.separator();
                                ui.strong("CFX AutoPull");
                                ui.small(format!("v{} · SMDZ Studios", env!("CARGO_PKG_VERSION")));
                                ui.hyperlink_to(t("Installation guide"), "https://github.com/smdz-studios/cfx-autopull/blob/main/INSTALL.md");
                                ui.hyperlink_to("FAQ", "https://github.com/smdz-studios/cfx-autopull/blob/main/FAQ.md");
                                if ui.button(t("Credits")).help(show_tooltips, t("tip.credits")).clicked() { show_credits = true; }
                            },
                        }
                        ui.add_space(10.0);
                    });
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(t("Minimize to tray")).help(show_tooltips, t("tip.tray")).clicked() { minimize = true; }
                        if ui.button(t("Exit application")).help(show_tooltips, t("tip.exit")).clicked() { exit = true; }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.small(t("Preferences are saved automatically."));
                        });
                    });
                });
            self.settings_open = open && !show_credits && !repeat_tutorial;
            if show_credits { self.credits_open = true; }
            if repeat_tutorial {
                self.discovery_open = false;
                self.credits_open = false;
                self.tutorial = Some(crate::tutorial::Tutorial::new());
                ctx.request_repaint();
            }
            if previous_page != self.settings_page { ctx.request_repaint(); }
            if choose_folder { self.change_config_folder(); }
            if minimize {
                self.settings_open = false;
                self.remember_window(ctx);
                if self.config != self.saved_config || self.password != self.saved_password { self.save_settings(false); }
                self.hide_window(ctx);
            }
            if exit { self.request_exit(ctx); }
        }
        if self.credits_open {
            let mut open = self.credits_open;
            egui::Window::new(t("Credits"))
                .id(egui::Id::new("credits_window"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(360.0)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(8.0);
                        ui.heading("CFX AutoPull");
                        ui.label(format!("{} {}", t("Version"), env!("CARGO_PKG_VERSION")));
                        ui.add_space(8.0);
                        ui.label(t("Developed and maintained by"));
                        ui.heading("SMDZ Studios");
                        ui.label("Push, Pull, Test.");
                    });
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(6.0);
                    credit_link(ui, egui::include_image!("../assets/icons/discord.svg"), "Discord", t("Community & support"), "https://discord.gg/6HPcHR4N8m");
                    ui.add_space(5.0);
                    credit_link(ui, egui::include_image!("../assets/icons/store.svg"), "Tebex", t("FiveM & RedM resources"), "https://smdz-studios.tebex.io/");
                    ui.add_space(5.0);
                    credit_link(ui, egui::include_image!("../assets/icons/globe.svg"), t("Official website"), "smdzstudios.com", "https://smdzstudios.com/");
                    ui.add_space(5.0);
                    credit_link(ui, egui::include_image!("../assets/icons/github.svg"), "GitHub", t("GitHub repository"), "https://github.com/smdz-studios/cfx-autopull");
                    ui.add_space(10.0);
                    ui.separator();
                    ui.small(t("Copyright © 2024 SMDZ Studios. All rights reserved."));
                    ui.small(t("Proprietary freeware. Not affiliated with Cfx.re or Rockstar Games."));
                    ui.add_space(6.0);
                });
            self.credits_open = open;
        }
        if self.exit_prompt && self.tutorial.is_none() {
            let mut confirm = false;
            let mut cancel = false;
            let modal = egui::Modal::new(egui::Id::new("confirm_exit")).show(ctx, |ui| {
                ui.set_width(360.0);
                ui.heading(t("Exit application"));
                ui.add_space(6.0);
                ui.label(t("exit.confirm"));
                ui.checkbox(&mut self.exit_skip, t("Do not ask again"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(t("Cancel")).clicked() { cancel = true; }
                    if ui.button(t("Exit application")).clicked() { confirm = true; }
                });
            });
            if modal.should_close() || cancel { self.exit_prompt = false; }
            if confirm {
                if self.exit_skip { self.config.confirm_exit = false; }
                self.finish_exit(ctx);
            }
        }
        if let Some(tutorial) = &mut self.tutorial {
            if tutorial.show(ctx, &mut self.config.language, &targets) {
                self.tutorial = None;
                self.config.tutorial_seen = true;
                ctx.request_repaint();
            }
        }
        if self.config.endpoint != previous_config.endpoint || self.password != previous_password {
            self.health.invalidate(&self.config.endpoint, &self.password);
            ctx.request_repaint();
        }
        if self.config.language != previous_config.language {
            if let Some(tray) = &self.tray { tray.language(self.config.language); }
        }
        if self.config != previous_config || self.password != previous_password {
            if self.config.repositories != previous_config.repositories || self.config.automatic != previous_config.automatic || self.config.endpoint != previous_config.endpoint || self.config.interval != previous_config.interval || self.config.quiet_logs != previous_config.quiet_logs || self.password != previous_password {
                self.runtime.configure(&self.config, &self.password);
            }
            if !self.save_blocked {
                self.save_at = Some(Instant::now() + Duration::from_millis(500));
                if self.config.start_with_windows != previous_config.start_with_windows || self.config.start_minimized != previous_config.start_minimized {
                    self.save_settings(false);
                }
            }
        }
        if let Some(deadline) = self.save_at {
            if Instant::now() >= deadline || ctx.input(|i| i.viewport().close_requested()) {
                self.save_settings(false);
            } else {
                ctx.request_repaint_after(deadline.saturating_duration_since(Instant::now()));
            }
        }
        if let Some(mode) = action.filter(|_| self.tutorial.is_none()) {
            self.runtime.configure(&self.config, &self.password);
            if self.runtime.request(mode) { ctx.request_repaint(); }
        }
        if let Some(started) = self.opening {
            let elapsed = started.elapsed().as_secs_f32();
            if elapsed < 0.24 {
                let progress = (elapsed / 0.24).clamp(0.0, 1.0);
                let alpha = ((1.0 - progress).powi(2) * 255.0) as u8;
                let bg = ctx.style().visuals.panel_fill;
                let color = egui::Color32::from_rgba_unmultiplied(bg.r(), bg.g(), bg.b(), alpha);
                ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("opening_fade")))
                    .rect_filled(ctx.screen_rect(), 0.0, color);
                ctx.request_repaint_after(Duration::from_millis(16));
            }
        }
    }
}

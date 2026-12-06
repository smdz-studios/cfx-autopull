use crate::{config::{self, Config, Repository, StoredCredential}, credentials, deploy::{self, Event, Mode}, i18n::Language};
use eframe::egui;
use std::{collections::VecDeque, sync::mpsc::{self, Receiver}, time::{Duration, Instant}};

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
    next: Instant,
    worker: Option<Receiver<Event>>,
    logs: VecDeque<String>,
    health: crate::health::Health,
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
        let mut app = Self {
            saved_config: config.clone(), saved_password: password.clone(),
            config, password, save_at: None, save_blocked: error.is_some(),
            credential_unavailable: credential_error.is_some(), credits_open: false, settings_open: false,
            next: Instant::now() + Duration::from_secs(2), worker: None, logs: VecDeque::new(), health: crate::health::Health::new(),
        };
        if let Some(e) = error {
            app.log(format!("[ERROR] Configuration: {e}. Automatic saving is disabled to protect the existing file. Use Save settings to replace it explicitly."));
        }
        if let Some(e) = credential_error {
            app.config.automatic = false;
            app.log(format!("[WARN] {e}. Enter the password again; monitoring is paused."));
        }
        app.log("[INFO] Ready. Add local repositories to begin.".into());
        app
    }

    fn log(&mut self, message: String) {
        if self.logs.len() >= 500 { self.logs.pop_front(); }
        self.logs.push_back(message);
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

    fn start(&mut self, mode: Mode, ctx: &egui::Context) {
        if self.worker.is_some() { return; }
        let (tx, rx) = mpsc::channel();
        let config = self.config.clone();
        let password = self.password.clone();
        let ctx = ctx.clone();
        self.worker = Some(rx);
        std::thread::spawn(move || {
            deploy::run(config, password, mode, &tx);
            let _ = tx.send(Event::Done);
            ctx.request_repaint();
        });
        self.log("[INFO] Operation started".into());
    }

    fn poll(&mut self) {
        let mut done = false;
        let mut messages = Vec::new();
        if let Some(rx) = &self.worker {
            loop {
                match rx.try_recv() {
                    Ok(Event::Message(message)) => messages.push(message),
                    Ok(Event::Done) => { done = true; break; }
                    Err(mpsc::TryRecvError::Disconnected) => {
                        done = true;
                        messages.push("[WARN] Worker disconnected".into());
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                }
            }
        }
        for msg in messages { self.log(msg); }
        if done {
            self.worker = None;
            self.next = Instant::now() + Duration::from_secs(self.config.interval.clamp(5, 3600));
            self.log("[INFO] Operation ended".into());
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll();
        if self.config.automatic && self.worker.is_none() && Instant::now() >= self.next {
            self.start(Mode::Sync, ctx);
        }
        if self.worker.is_some() { ctx.request_repaint_after(Duration::from_millis(250)); }
        else if self.config.automatic { ctx.request_repaint_after(self.next.saturating_duration_since(Instant::now())); }

        let previous_config = self.config.clone();
        let previous_password = self.password.clone();
        let language = self.config.language;
        let t = |key: &'static str| language.text(key);
        let busy = self.worker.is_some();
        self.health.update(ctx, &self.config.endpoint, &self.password, busy);
        let mut action = None;
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.heading("CFX AutoPull");
                ui.label(format!("v{}", env!("CARGO_PKG_VERSION")));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let icon = egui::Image::new(egui::include_image!("../assets/icons/settings.svg"))
                        .fit_to_exact_size(egui::vec2(20.0, 20.0))
                        .tint(ui.visuals().text_color());
                    if ui.add(egui::ImageButton::new(icon)).on_hover_text(t("Settings")).clicked() {
                        self.settings_open = !self.settings_open;
                        self.credits_open = false;
                    }
                    ui.label("SMDZ Studios");
                });
            });
            ui.label("Push. Pull. Play. | FiveM & RedM");
            ui.add_space(8.0);
        });

        egui::TopBottomPanel::bottom("activity").resizable(true).default_height(180.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(t("Activity"));
                if ui.button(t("Clear")).clicked() { self.logs.clear(); }
            });
            egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                for line in &self.logs { crate::log_view::show(ui, line); }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                let was_automatic = self.config.automatic;
                ui.checkbox(&mut self.config.automatic, t("Automatic sync"));
                if !was_automatic && self.config.automatic { self.next = Instant::now(); ctx.request_repaint(); }
                if ui.add_enabled(!busy, egui::Button::new(t("Sync now"))).clicked() { action = Some(Mode::Sync); }
                ui.label(if busy { t("Working...") } else if self.config.automatic { t("Monitoring") } else { t("Paused") });
            });
            ui.separator();
            ui.add_enabled_ui(!busy, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(t("Development server"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let status = self.health.status;
                        let color = match status {
                            crate::health::Status::Connected => egui::Color32::from_rgb(34, 197, 94),
                            crate::health::Status::Disconnected => egui::Color32::from_rgb(239, 68, 68),
                            crate::health::Status::Checking => egui::Color32::from_rgb(234, 179, 8),
                            crate::health::Status::Unconfigured => ui.visuals().weak_text_color(),
                        };
                        ui.label(t(status.label())).on_hover_text(t("RCON checked every 30 seconds"));
                        let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                        ui.painter().circle_filled(rect.center(), 4.0, color);
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(t("RCON endpoint"));
                    if ui.text_edit_singleline(&mut self.config.endpoint).changed() {
                        self.password.clear();
                        self.config.credential = None;
                        self.credential_unavailable = false;
                    }
                    ui.label(t("Password"));
                    ui.add(egui::TextEdit::singleline(&mut self.password).password(true));
                });
                ui.small(t("Settings are saved automatically. RCON passwords are protected by Windows DPAPI. Use localhost or a private network."));
                ui.horizontal(|ui| {
                    ui.label(t("Interval (seconds)"));
                    ui.add(egui::DragValue::new(&mut self.config.interval).range(5..=3600));
                    if ui.button(t("Save settings")).clicked() {
                        self.save_settings(true);
                    }
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.heading(t("Repositories"));
                    if ui.button(t("+ Add repository")).clicked() { self.config.repositories.push(Repository::default()); }
                });
                let mut remove = None;
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (i, repo) in self.config.repositories.iter_mut().enumerate() {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut repo.enabled, t("Monitor"));
                                ui.checkbox(&mut repo.deploy, t("Auto deploy"));
                                if ui.button(t("Deploy only")).clicked() { action = Some(Mode::Restart(i)); }
                                if ui.button(t("Remove")).clicked() { remove = Some(i); }
                            });
                            ui.horizontal(|ui| {
                                ui.label(t("Local root"));
                                ui.add(egui::TextEdit::singleline(&mut repo.path).desired_width(f32::INFINITY));
                            });
                            ui.horizontal(|ui| {
                                ui.label(t("Branch"));
                                ui.text_edit_singleline(&mut repo.branch);
                                ui.label(t("Resource"));
                                ui.text_edit_singleline(&mut repo.resource);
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
        if let Some(mode) = action { self.start(mode, ctx); }
        if self.settings_open {
            let mut open = self.settings_open;
            let mut show_credits = false;
            egui::Window::new(t("Settings"))
                .id(egui::Id::new("settings_window"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(340.0)
                .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-16.0, 58.0))
                .show(ctx, |ui| {
                    ui.set_min_width(300.0);
                    ui.heading(t("Appearance"));
                    if ui.checkbox(&mut self.config.dark, t("Dark mode")).changed() {
                        ctx.set_visuals(if self.config.dark { egui::Visuals::dark() } else { egui::Visuals::light() });
                    }
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.heading(t("Language"));
                    ui.small(t("Choose your preferred language"));
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical().id_salt("settings_languages").max_height(280.0).show(ui, |ui| {
                        for option in Language::ALL {
                            ui.horizontal(|ui| {
                                let selected = self.config.language == option;
                                let flag = egui::Image::new(crate::icons::flag(option))
                                    .fit_to_exact_size(egui::vec2(24.0, 16.0))
                                    .sense(egui::Sense::click());
                                let flag_clicked = ui.add(flag).clicked();
                                let clicked = ui.selectable_label(selected, option.name()).clicked();
                                if flag_clicked || clicked {
                                    self.config.language = option;
                                    ctx.request_repaint();
                                }
                            });
                            ui.add_space(3.0);
                        }
                    });
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);
                    if ui.button(t("Credits")).clicked() { show_credits = true; }
                });
            self.settings_open = open && !show_credits;
            if show_credits { self.credits_open = true; }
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
                        ui.label("Push. Pull. Play.");
                    });
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.label(t("Community & support"));
                    ui.hyperlink_to(t("Join our Discord"), "https://discord.gg/6HPcHR4N8m");
                    ui.add_space(6.0);
                    ui.label(t("FiveM & RedM resources"));
                    ui.hyperlink_to(t("Visit our official store"), "https://smdz-studios.tebex.io/");
                    ui.add_space(6.0);
                    ui.hyperlink_to(t("Official website"), "https://smdzstudios.com/");
                    ui.hyperlink_to(t("GitHub repository"), "https://github.com/smdz-studios/cfx-autopull");
                    ui.add_space(10.0);
                    ui.separator();
                    ui.small(t("Copyright © 2026 SMDZ Studios. All rights reserved."));
                    ui.small(t("Proprietary freeware. Not affiliated with Cfx.re or Rockstar Games."));
                    ui.add_space(6.0);
                });
            self.credits_open = open;
        }
        if self.config.endpoint != previous_config.endpoint || self.password != previous_password {
            self.health.invalidate(&self.config.endpoint, &self.password);
            ctx.request_repaint();
        }
        if self.config != previous_config || self.password != previous_password {
            if !self.save_blocked {
                self.save_at = Some(Instant::now() + Duration::from_millis(500));
            }
        }
        if let Some(deadline) = self.save_at {
            if Instant::now() >= deadline || ctx.input(|i| i.viewport().close_requested()) {
                self.save_settings(false);
            } else {
                ctx.request_repaint_after(deadline.saturating_duration_since(Instant::now()));
            }
        }
    }
}

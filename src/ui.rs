use crate::{config::{self, Config, Repository}, deploy::{self, Event, Mode}};
use eframe::egui;
use std::{collections::VecDeque, sync::mpsc::{self, Receiver}, time::{Duration, Instant}};

pub struct App {
    config: Config,
    password: String,
    automatic: bool,
    credits_open: bool,
    next: Instant,
    worker: Option<Receiver<Event>>,
    logs: VecDeque<String>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (config, error) = match config::load() {
            Ok(config) => (config, None),
            Err(error) => (Config::default(), Some(error)),
        };
        cc.egui_ctx.set_visuals(if config.dark { egui::Visuals::dark() } else { egui::Visuals::light() });
        let mut app = Self { config, password: String::new(), automatic: false, credits_open: false, next: Instant::now(), worker: None, logs: VecDeque::new() };
        if let Some(e) = error { app.log(format!("[ERROR] Configuration: {e}")); }
        app.log("[INFO] Ready. Add local repositories to begin.".into());
        app
    }

    fn log(&mut self, message: String) {
        if self.logs.len() >= 500 { self.logs.pop_front(); }
        self.logs.push_back(message);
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
        if self.automatic && self.worker.is_none() && Instant::now() >= self.next {
            self.start(Mode::Sync, ctx);
        }
        if self.worker.is_some() { ctx.request_repaint_after(Duration::from_millis(250)); }
        else if self.automatic { ctx.request_repaint_after(self.next.saturating_duration_since(Instant::now())); }

        let busy = self.worker.is_some();
        let mut action = None;
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.heading("CFX AutoPull");
                ui.label(format!("v{}", env!("CARGO_PKG_VERSION")));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.checkbox(&mut self.config.dark, "Dark mode").changed() {
                        ctx.set_visuals(if self.config.dark { egui::Visuals::dark() } else { egui::Visuals::light() });
                    }
                    if ui.button("Credits").clicked() { self.credits_open = true; }
                    ui.label("SMDZ Studios");
                });
            });
            ui.label("Push. Pull. Play. | FiveM & RedM");
            ui.add_space(8.0);
        });

        egui::TopBottomPanel::bottom("activity").resizable(true).default_height(180.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Activity");
                if ui.button("Clear").clicked() { self.logs.clear(); }
            });
            egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                for line in &self.logs { ui.monospace(line); }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                let was_automatic = self.automatic;
                ui.checkbox(&mut self.automatic, "Automatic sync");
                if !was_automatic && self.automatic { self.next = Instant::now(); ctx.request_repaint(); }
                if ui.add_enabled(!busy, egui::Button::new("Sync now")).clicked() { action = Some(Mode::Sync); }
                ui.label(if busy { "Working..." } else if self.automatic { "Monitoring" } else { "Paused" });
            });
            ui.separator();
            ui.add_enabled_ui(!busy, |ui| {
                ui.heading("Development server");
                ui.horizontal(|ui| {
                    ui.label("RCON endpoint");
                    ui.text_edit_singleline(&mut self.config.endpoint);
                    ui.label("Password");
                    ui.add(egui::TextEdit::singleline(&mut self.password).password(true));
                });
                ui.small("Password is session-only. RCON is unencrypted; use localhost or a private network.");
                ui.horizontal(|ui| {
                    ui.label("Interval (seconds)");
                    ui.add(egui::DragValue::new(&mut self.config.interval).range(5..=3600));
                    if ui.button("Save settings").clicked() {
                        match config::save(&self.config) {
                            Ok(()) => self.log("[OK] Settings saved".into()),
                            Err(e) => self.log(format!("[ERROR] Save failed: {e}")),
                        }
                    }
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.heading("Repositories");
                    if ui.button("+ Add repository").clicked() { self.config.repositories.push(Repository::default()); }
                });
                let mut remove = None;
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (i, repo) in self.config.repositories.iter_mut().enumerate() {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut repo.enabled, "Monitor");
                                ui.checkbox(&mut repo.deploy, "Auto deploy");
                                if ui.button("Deploy only").clicked() { action = Some(Mode::Restart(i)); }
                                if ui.button("Remove").clicked() { remove = Some(i); }
                            });
                            ui.horizontal(|ui| {
                                ui.label("Local root");
                                ui.add(egui::TextEdit::singleline(&mut repo.path).desired_width(f32::INFINITY));
                            });
                            ui.horizontal(|ui| {
                                ui.label("Branch");
                                ui.text_edit_singleline(&mut repo.branch);
                                ui.label("Resource");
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
        if self.credits_open {
            let mut open = self.credits_open;
            egui::Window::new("Credits")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(360.0)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(8.0);
                        ui.heading("CFX AutoPull");
                        ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
                        ui.add_space(8.0);
                        ui.label("Developed and maintained by");
                        ui.heading("SMDZ Studios");
                        ui.label("Push. Pull. Play.");
                    });
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.label("Community & support");
                    ui.hyperlink_to("Join our Discord", "https://discord.gg/6HPcHR4N8m");
                    ui.add_space(6.0);
                    ui.label("FiveM & RedM resources");
                    ui.hyperlink_to("Visit our official store", "https://smdz-studios.tebex.io/");
                    ui.add_space(6.0);
                    ui.hyperlink_to("Official website", "https://smdzstudios.com/");
                    ui.hyperlink_to("GitHub repository", "https://github.com/smdz-studios/cfx-autopull");
                    ui.add_space(10.0);
                    ui.separator();
                    ui.small("Copyright © 2026 SMDZ Studios. All rights reserved.");
                    ui.small("Proprietary freeware. Not affiliated with Cfx.re or Rockstar Games.");
                    ui.add_space(6.0);
                });
            self.credits_open = open;
        }
    }
}

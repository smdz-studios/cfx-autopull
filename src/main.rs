#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod config;
mod app_icon;
mod desktop;
mod tray;
mod tutorial;
mod runtime;
mod startup;
mod health;
mod log_view;
mod i18n;
mod icons;
mod credentials;
mod git;
mod rcon;
mod deploy;
mod ui;
mod updates;

pub const WINDOW_TITLE: &str = "CFX AutoPull — Created by SMDZ Studios";

fn main() -> eframe::Result<()> {
    #[cfg(windows)]
    let _instance = match startup::Instance::acquire() {
        Some(instance) => instance,
        None => return Ok(()),
    };
    let config = config::load().unwrap_or_default();
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title(WINDOW_TITLE)
        .with_taskbar(true)
        .with_icon(eframe::egui::IconData { rgba: app_icon::rgba(64), width: 64, height: 64 })
        .with_inner_size(config.window_size.filter(|s| s[0] >= 760 && s[1] >= 540 && s[0] <= 7680 && s[1] <= 4320).map(|s| [s[0] as f32, s[1] as f32]).unwrap_or([1040.0, 720.0]))
        .with_min_inner_size([760.0, 540.0])
        .with_maximized(config.window_maximized);
    if let Some([x, y]) = config.window_position.filter(|p| (-16000..16000).contains(&p[0]) && (-16000..16000).contains(&p[1])) {
        viewport = viewport.with_position([x as f32, y as f32]);
    }
    let options = eframe::NativeOptions {
        vsync: true,
        viewport,
        ..Default::default()
    };
    eframe::run_native("CFX AutoPull", options, Box::new(|cc| {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        Ok(Box::new(ui::App::new(cc)))
    }))
}

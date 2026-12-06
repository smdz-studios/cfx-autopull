use eframe::egui;

#[derive(Clone, Copy)]
pub enum Action { Open, Sync, Toggle, Exit }

#[cfg(windows)]
pub struct Tray {
    _icon: tray_icon::TrayIcon,
    actions: std::sync::mpsc::Receiver<Action>,
    items: [tray_icon::menu::MenuItem; 4],
}

#[cfg(windows)]
impl Tray {
    pub fn new(ctx: &egui::Context, language: crate::i18n::Language) -> Result<Self, String> {
        use tray_icon::{menu::{Menu, MenuItem, MenuEvent}, Icon, TrayIconBuilder, TrayIconEvent, MouseButton, MouseButtonState};
        let items = ["Open application", "Sync now", "Toggle monitoring", "Exit application"].map(|key| MenuItem::new(language.text(key), true, None));
        let menu = Menu::new();
        for item in &items { menu.append(item).map_err(|e| e.to_string())?; }
        let icon = Icon::from_rgba(crate::app_icon::rgba(32), 32, 32).map_err(|e| e.to_string())?;
        let tray = TrayIconBuilder::new().with_tooltip("CFX AutoPull").with_menu(Box::new(menu)).with_menu_on_left_click(false).with_icon(icon).build().map_err(|e| e.to_string())?;
        let (tx, actions) = std::sync::mpsc::channel();
        let ids = items.each_ref().map(|item| item.id().clone());
        let repaint = ctx.clone();
        let menu_tx = tx.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            if let Some(i) = ids.iter().position(|id| id == &event.id) {
                let action = [Action::Open, Action::Sync, Action::Toggle, Action::Exit][i];
                let _ = menu_tx.send(action);
                crate::desktop::wake_window();
                repaint.request_repaint();
            }
        }));
        let repaint = ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if matches!(event, TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }) {
                let _ = tx.send(Action::Open);
                crate::desktop::wake_window();
                repaint.request_repaint();
            }
        }));
        Ok(Self { _icon: tray, actions, items })
    }
    pub fn drain(&self) -> Vec<Action> { self.actions.try_iter().collect() }
    pub fn language(&self, language: crate::i18n::Language) {
        for (item, key) in self.items.iter().zip(["Open application", "Sync now", "Toggle monitoring", "Exit application"]) { item.set_text(language.text(key)); }
    }
}

#[cfg(not(windows))]
pub struct Tray;

#[cfg(not(windows))]
impl Tray {
    pub fn new(_: &egui::Context, _: crate::i18n::Language) -> Result<Self, String> { Err("Windows tray unavailable".into()) }
    pub fn drain(&self) -> Vec<Action> { Vec::new() }
    pub fn language(&self, _: crate::i18n::Language) {}
}

use eframe::egui;

pub fn tag(line: &str) -> Option<(&str, &str)> {
    let end = line.strip_prefix('[')?.find(']')? + 2;
    let (tag, rest) = line.split_at(end);
    match tag {
        "[ERROR]" | "[WARN]" | "[INFO]" | "[OK]" | "[GIT]" | "[RCON]" | "[SQL]" | "[DEBUG]" => Some((tag, rest)),
        _ => None,
    }
}

pub struct Entry {
    pub time: String,
    pub message: String,
}

impl Entry {
    pub fn new(message: String) -> Self {
        Self { time: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(), message }
    }
    pub fn display(&self) -> String { format!("{} {}", self.time, self.message) }
}

pub fn show(ui: &mut egui::Ui, entry: &Entry) {
    let line = &entry.message;
    let dark = ui.visuals().dark_mode;
    let foreground = ui.visuals().text_color();
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let mut job = egui::text::LayoutJob::default();
    job.append(&format!("{}  ", entry.time), 0.0, egui::TextFormat { font_id: font.clone(), color: ui.visuals().weak_text_color(), ..Default::default() });
    if let Some((tag, rest)) = tag(line) {
        let color = match (tag, dark) {
            ("[ERROR]", true) => egui::Color32::from_rgb(248, 113, 113),
            ("[ERROR]", false) => egui::Color32::from_rgb(185, 28, 28),
            ("[WARN]", true) => egui::Color32::from_rgb(250, 204, 21),
            ("[WARN]", false) => egui::Color32::from_rgb(161, 98, 7),
            ("[OK]", true) => egui::Color32::from_rgb(74, 222, 128),
            ("[OK]", false) => egui::Color32::from_rgb(21, 128, 61),
            ("[INFO]", true) => egui::Color32::from_rgb(96, 165, 250),
            ("[INFO]", false) => egui::Color32::from_rgb(29, 78, 216),
            ("[GIT]", true) => egui::Color32::from_rgb(251, 146, 60),
            ("[GIT]", false) => egui::Color32::from_rgb(194, 65, 12),
            ("[RCON]", true) => egui::Color32::from_rgb(34, 211, 238),
            ("[RCON]", false) => egui::Color32::from_rgb(14, 116, 144),
            ("[SQL]", true) => egui::Color32::from_rgb(192, 132, 252),
            ("[SQL]", false) => egui::Color32::from_rgb(126, 34, 206),
            _ => ui.visuals().weak_text_color(),
        };
        job.append(tag, 0.0, egui::TextFormat { font_id: font.clone(), color, ..Default::default() });
        job.append(rest, 0.0, egui::TextFormat { font_id: font, color: foreground, ..Default::default() });
    } else {
        job.append(line, 0.0, egui::TextFormat { font_id: font, color: foreground, ..Default::default() });
    }
    ui.add(egui::Label::new(job).wrap());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recognizes_only_leading_known_tags() {
        assert_eq!(tag("[WARN] local changes"), Some(("[WARN]", " local changes")));
        assert_eq!(tag("[RCON] test"), Some(("[RCON]", " test")));
        assert_eq!(tag("message [ERROR]"), None);
        assert_eq!(tag("[unknown] text"), None);
        assert_eq!(tag("[ERROR"), None);
    }
}

#[derive(Default)]
pub struct HealthLog {
    last: Option<(crate::health::Status, Option<&'static str>)>,
}

impl HealthLog {
    pub fn observe(&mut self, status: crate::health::Status, detail: Option<&'static str>, language: crate::i18n::Language) -> Option<String> {
        use crate::health::Status;
        let state = (status, detail);
        if self.last == Some(state) { return None; }
        self.last = Some(state);
        let tag = match status {
            Status::Connected => "OK",
            Status::Disconnected | Status::InvalidConfiguration | Status::AuthenticationRejected | Status::ServerDisabled => "WARN",
            _ => "RCON",
        };
        let mut line = if status == Status::Unconfigured { format!("[{tag}] RCON: {}", language.text(status.label())) } else { format!("[{tag}] {}", language.text(status.label())) };
        if let Some(detail) = detail {
            line.push_str(" | ");
            line.push_str(language.text(detail));
        }
        Some(line)
    }
}

#[cfg(test)]
mod health_log_tests {
    use super::*;
    use crate::{health::Status, i18n::Language};

    #[test]
    fn logs_only_changes_and_uses_actual_result() {
        let mut log = HealthLog::default();
        assert_eq!(log.observe(Status::Checking, None, Language::En).as_deref(), Some("[RCON] Checking RCON"));
        assert!(log.observe(Status::Checking, None, Language::En).is_none());
        assert_eq!(log.observe(Status::Connected, None, Language::Es).as_deref(), Some("[OK] RCON verificado"));
        assert!(log.observe(Status::Connected, None, Language::Es).is_none());
        assert!(log.observe(Status::AuthenticationRejected, None, Language::En).unwrap().starts_with("[WARN]"));
    }
}

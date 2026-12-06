use eframe::egui;

fn tag(line: &str) -> Option<(&str, &str)> {
    let end = line.strip_prefix('[')?.find(']')? + 2;
    let (tag, rest) = line.split_at(end);
    match tag {
        "[ERROR]" | "[WARN]" | "[INFO]" | "[OK]" | "[GIT]" | "[RCON]" | "[SQL]" | "[DEBUG]" => Some((tag, rest)),
        _ => None,
    }
}

pub fn show(ui: &mut egui::Ui, line: &str) {
    let dark = ui.visuals().dark_mode;
    let foreground = ui.visuals().text_color();
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let mut job = egui::text::LayoutJob::default();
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

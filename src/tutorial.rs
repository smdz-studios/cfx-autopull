use crate::i18n::Language;
use eframe::egui;
use std::time::{Duration, Instant};

pub const STEPS: usize = 8;
pub const ID: &str = "first_run_tutorial";

const TITLES: [&str; STEPS] = ["Welcome to CFX AutoPull", "Development server", "Repositories", "Auto deploy", "Automatic sync", "Activity", "Session statistics", "Settings"];
const TEXTS: [&str; STEPS] = ["tour.welcome", "tour.server", "tour.repositories", "tour.deploy", "tour.sync", "tour.activity", "tour.stats", "tour.settings"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Navigation { Previous, Next, Skip }

pub struct Tutorial {
    step: usize,
    started: Instant,
    previous_target: Option<egui::Rect>,
    current_target: Option<egui::Rect>,
    bar_from: f32,
    bar_current: f32,
}

impl Tutorial {
    pub fn new() -> Self {
        Self { step: 0, started: Instant::now(), previous_target: None, current_target: None, bar_from: 0.0, bar_current: 0.0 }
    }

    fn navigate(&mut self, action: Navigation) -> bool {
        let next = match action {
            Navigation::Skip => return true,
            Navigation::Next if self.step + 1 == STEPS => return true,
            Navigation::Next => self.step + 1,
            Navigation::Previous => self.step.saturating_sub(1),
        };
        if next != self.step {
            self.step = next;
            self.started = Instant::now();
            self.previous_target = self.current_target;
            self.bar_from = self.bar_current;
        }
        false
    }

    pub fn show(&mut self, ctx: &egui::Context, language: &mut Language, targets: &[Option<egui::Rect>; STEPS]) -> bool {
        let screen = ctx.screen_rect();
        let target = targets[self.step].map(|r| r.expand(5.0).intersect(screen));
        let progress = (self.started.elapsed().as_secs_f32() / 0.26).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - progress).powi(3);
        let highlight = match (self.previous_target, target) {
            (Some(from), Some(to)) if progress < 1.0 => Some(egui::Rect::from_min_max(from.min.lerp(to.min, eased), from.max.lerp(to.max, eased)).intersect(screen)),
            (_, to) => to,
        };
        self.current_target = highlight;
        let destination = (self.step + 1) as f32 / STEPS as f32;
        self.bar_current = self.bar_from + (destination - self.bar_from) * eased;
        if progress < 1.0 { ctx.request_repaint_after(Duration::from_millis(16)); }
        let id = egui::Id::new(ID);
        let anchor = match target {
            Some(rect) if rect.center().y > screen.center().y => egui::Align2::CENTER_TOP,
            Some(_) => egui::Align2::CENTER_BOTTOM,
            None => egui::Align2::CENTER_CENTER,
        };
        let offset = match anchor {
            egui::Align2::CENTER_TOP => egui::vec2(0.0, 16.0),
            egui::Align2::CENTER_BOTTOM => egui::vec2(0.0, -16.0),
            _ => egui::Vec2::ZERO,
        };
        let area = egui::Modal::default_area(id).anchor(anchor, offset);
        let painter = ctx.layer_painter(area.layer());
        let shade = egui::Color32::from_black_alpha(155);
        if let Some(rect) = highlight.filter(|r| r.is_positive()) {
            for part in [
                egui::Rect::from_min_max(screen.min, egui::pos2(screen.max.x, rect.min.y)),
                egui::Rect::from_min_max(egui::pos2(screen.min.x, rect.max.y), screen.max),
                egui::Rect::from_min_max(egui::pos2(screen.min.x, rect.min.y), egui::pos2(rect.min.x, rect.max.y)),
                egui::Rect::from_min_max(egui::pos2(rect.max.x, rect.min.y), egui::pos2(screen.max.x, rect.max.y)),
            ] {
                if part.is_positive() { painter.rect_filled(part, 0.0, shade); }
            }
            painter.rect_stroke(rect, 5.0, egui::Stroke::new(2.0, egui::Color32::from_rgb(96, 165, 250)), egui::StrokeKind::Inside);
        } else {
            painter.rect_filled(screen, 0.0, shade);
        }

        let mut action = None;
        let current_language = *language;
        let t = |key| current_language.text(key);
        let modal = egui::Modal::new(id).area(area).backdrop_color(egui::Color32::TRANSPARENT)
            .frame(egui::Frame::popup(&ctx.style()).inner_margin(egui::Margin::same(16)))
            .show(ctx, |ui| {
                ui.set_width((screen.width() - 70.0).clamp(280.0, 520.0));
                ui.horizontal(|ui| {
                    ui.strong(t("Guided tutorial"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.small(format!("{} / {}", self.step + 1, STEPS));
                    });
                });
                ui.add(egui::ProgressBar::new(self.bar_current).desired_height(4.0));
                ui.add_space(8.0);
                ui.scope(|ui| {
                    ui.multiply_opacity(0.35 + 0.65 * eased);
                    ui.heading(t(TITLES[self.step]));
                    ui.add_space(5.0);
                    ui.label(t(TEXTS[self.step]));
                });
                ui.add_space(10.0);
                if self.step == 0 {
                    let mut selected = *language;
                    egui::ComboBox::from_id_salt("tour_language").selected_text(current_language.name()).show_ui(ui, |ui| {
                        for option in Language::ALL {
                            ui.horizontal(|ui| {
                                ui.add(egui::Image::new(crate::icons::flag(option)).fit_to_exact_size(egui::vec2(24.0, 16.0)));
                                ui.selectable_value(&mut selected, option, option.name());
                            });
                        }
                    });
                    if *language != selected {
                        *language = selected;
                        ctx.request_repaint();
                    }
                    ui.add_space(8.0);
                }
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if ui.button(language.text("Skip tutorial")).clicked() { action = Some(Navigation::Skip); }
                    if ui.add_enabled(self.step > 0, egui::Button::new(language.text("Previous"))).clicked() { action = Some(Navigation::Previous); }
                    let label = if self.step + 1 == STEPS { "Finish tutorial" } else { "Next" };
                    if ui.button(egui::RichText::new(language.text(label)).strong()).clicked() { action = Some(Navigation::Next); }
                });
            });
        if modal.is_top_modal && !modal.any_popup_open && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) { action = Some(Navigation::Skip); }
        if let Some(action) = action {
            let finished = self.navigate(action);
            ctx.request_repaint();
            finished
        } else { false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_does_not_wait_for_animation() {
        let mut tour = Tutorial::new();
        assert!(!tour.navigate(Navigation::Previous));
        assert_eq!(tour.step, 0);
        for step in 1..STEPS {
            assert!(!tour.navigate(Navigation::Next));
            assert_eq!(tour.step, step);
        }
        assert!(tour.navigate(Navigation::Next));
        assert!(Tutorial::new().navigate(Navigation::Skip));
    }

    #[test]
    fn every_step_is_localized() {
        for language in Language::ALL {
            for key in TEXTS {
                assert_ne!(language.text(key), key);
                assert!(!language.text(key).is_empty());
                assert!(!language.text(key).contains(['→', '←', 'ⓘ', '✓', '⚠', '□', '�']));
                if language != Language::En { assert_ne!(language.text(key), Language::En.text(key)); }
            }
        }
    }
}

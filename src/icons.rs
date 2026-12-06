use crate::i18n::Language;
use eframe::egui;

pub fn flag(language: Language) -> egui::ImageSource<'static> {
    match language {
        Language::En => egui::include_image!("../assets/flags/us.svg"),
        Language::Es => egui::include_image!("../assets/flags/es.svg"),
        Language::De => egui::include_image!("../assets/flags/de.svg"),
        Language::Fr => egui::include_image!("../assets/flags/fr.svg"),
        Language::Pt => egui::include_image!("../assets/flags/pt.svg"),
        Language::PtBr => egui::include_image!("../assets/flags/br.svg"),
        Language::It => egui::include_image!("../assets/flags/it.svg"),
        Language::Nl => egui::include_image!("../assets/flags/nl.svg"),
        Language::Pl => egui::include_image!("../assets/flags/pl.svg"),
        Language::Tr => egui::include_image!("../assets/flags/tr.svg"),
        Language::Ru => egui::include_image!("../assets/flags/ru.svg"),
        Language::Sv => egui::include_image!("../assets/flags/se.svg"),
        Language::Da => egui::include_image!("../assets/flags/dk.svg"),
        Language::Nb => egui::include_image!("../assets/flags/no.svg"),
        Language::Fi => egui::include_image!("../assets/flags/fi.svg"),
    }
}

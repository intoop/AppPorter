use crate::prelude::*;

#[derive(Default)]
pub(super) struct App {
    page: Page,
    home: crate::pages::home::Home,
    library: crate::pages::library::Library,
    settings: crate::pages::settings::Settings,
}

#[derive(PartialEq, Default)]
enum Page {
    #[default]
    Home,
    Library,
    Settings,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("top_panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.page, Page::Home, "Home");
                ui.selectable_value(&mut self.page, Page::Library, "Library");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.selectable_value(&mut self.page, Page::Settings, "Settings");
                })
            });
        });

        egui::CentralPanel::default().show(ui, |ui| match self.page {
            Page::Home => self.home.ui(ui),
            Page::Library => self.library.ui(ui),
            Page::Settings => self.settings.ui(ui),
        });
    }
}

pub(crate) trait View {
    fn ui(&mut self, ui: &mut egui::Ui);
}

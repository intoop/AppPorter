use crate::prelude::*;

#[derive(Default)]
pub(super) struct App {
    state: State,
    pages: Pages,
    current: Current,
}

#[derive(Default)]
struct State {
    settings: appporter_app::settings::Settings,
}

#[derive(Default)]
struct Pages {
    home: crate::pages::home::Home,
    library: crate::pages::library::Library,
    settings: crate::pages::settings::Settings,
}

#[derive(PartialEq, Default)]
enum Current {
    #[default]
    Home,
    Library,
    Settings,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("top_panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.current, Current::Home, "Home");
                ui.selectable_value(&mut self.current, Current::Library, "Library");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.selectable_value(&mut self.current, Current::Settings, "Settings");
                })
            });
        });

        egui::CentralPanel::default().show(ui, |ui| match self.current {
            Current::Home => self.pages.home.ui(ui),
            Current::Library => self.pages.library.ui(ui),
            Current::Settings => self.pages.settings.ui(ui),
        });
    }
}

pub(crate) trait View {
    fn ui(&mut self, ui: &mut egui::Ui);
}

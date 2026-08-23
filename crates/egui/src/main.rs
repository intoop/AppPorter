#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub(crate) mod app;
pub(crate) mod pages {
    pub(crate) mod home;
    pub(crate) mod library;
    pub(crate) mod settings;
}
pub(crate) mod prelude;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        ..Default::default()
    };
    eframe::run_native(
        "AppPorter",
        options,
        Box::new(|cc| Ok(Box::<app::App>::default())),
    )
}

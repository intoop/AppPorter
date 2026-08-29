#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub(crate) mod app;
pub(crate) mod pages;
pub(crate) mod prelude;
pub(crate) mod states;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        ..Default::default()
    };
    eframe::run_native(
        "AppPorter",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}

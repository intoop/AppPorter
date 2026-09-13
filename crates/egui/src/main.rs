#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::ViewportBuilder;

pub(crate) mod app;
pub(crate) mod pages;
pub(crate) mod prelude;
pub(crate) mod states;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_min_inner_size([400.0, 300.0])
            .with_icon(
                eframe::icon_data::from_png_bytes(
                    &include_bytes!("../../../assets/appporter.png")[..],
                )
                .expect("failed to load icon"),
            ),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "AppPorter",
        options,
        Box::new(|cc| {
            egui_material_icons::initialize(&cc.egui_ctx);
            Ok(Box::new(app::App::new(cc)))
        }),
    )
}

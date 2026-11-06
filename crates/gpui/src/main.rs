mod app;
pub(crate) mod component {
    pub(crate) mod config;
    pub(crate) mod home;
    pub(crate) mod settings;
}
pub(crate) mod prelude;

use prelude::*;

fn main() {
    let app = gpui_kit::application().with_assets(gpui_kit::assets::AllAssets);

    app.run(move |cx| {
        gpui_kit::init(cx);

        let window_options = gpui_kit::WindowOptions {
            window_bounds: Some(gpui_kit::WindowBounds::Windowed(
                gpui_kit::Bounds::centered(None, size(px(800.), px(600.)), cx),
            )),
            window_min_size: Some(size(px(400.), px(300.))),
            titlebar: Some(gpui_kit::TitlebarOptions {
                appears_transparent: true,
                title: Some("AppPorter".into()),
                ..Default::default()
            }),
            app_id: Some("com.intoop.appporter".into()),
            ..Default::default()
        };

        if let Err(err) = gpui_kit::open_window(window_options, cx, |window, cx| {
            cx.new(|cx| app::App::new(window, cx))
        }) {
            tracing::error!("Failed to open window: {err}");
        }
    });
}

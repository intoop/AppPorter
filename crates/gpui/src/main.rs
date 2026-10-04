mod app;
pub(crate) mod component {
    pub(crate) mod home;
    pub(crate) mod settings;
}
pub(crate) mod prelude;

use appporter_core::config::{ConfigValue, ConfigValuePayload, FieldType};
use prelude::*;

fn main() {
    appporter_core::config::set_handler(|request| {
        let config_values = request
            .payload
            .config
            .0
            .iter()
            .flat_map(|section| &section.fields)
            .map(|field| {
                Some(match &field.r#type {
                    FieldType::String { default } => ConfigValue::String(default.clone()?),
                    FieldType::Number { default } => ConfigValue::Number((*default)?),
                    FieldType::Bool { default } => ConfigValue::Bool((*default)?),
                    FieldType::Select { default, .. } => {
                        ConfigValue::Select(vec![default.clone()?])
                    }
                    FieldType::Icon { default } => ConfigValue::Icon(default.clone()?),
                    FieldType::ChildPath { default, .. } => {
                        ConfigValue::ChildPath(default.clone()?)
                    }
                    FieldType::ExecutableType { default } => {
                        ConfigValue::ExecutableType((*default)?)
                    }
                    FieldType::Scope { default } => ConfigValue::Scope((*default)?),
                    FieldType::Path { default } => ConfigValue::Path(default.clone()?),
                })
            })
            .collect::<Option<Vec<_>>>();

        if let Some(config_values) = config_values {
            let _ = request.response.send(ConfigValuePayload {
                id: request.payload.id,
                config_values,
            });
        }
    });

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

        cx.spawn(async move |cx| {
            #[allow(clippy::expect_used)]
            cx.open_window(window_options, |window, cx| {
                let view = cx.new(|cx| app::App::new(window, cx));
                cx.new(|cx| gpui_kit::component::Root::new(view, window, cx))
            })
            .expect("Failed to open window");
        })
        .detach();
    });
}

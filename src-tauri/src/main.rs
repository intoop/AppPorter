#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub(crate) mod app;
pub(crate) mod core;
pub(crate) mod prelude;

use tauri::Manager;

#[tokio::main]
async fn main() -> Result<()> {
    if let Err(e) = run().await {
        eprintln!("Application error: {e}");
        app::integration::exit(1).await?;
    }
    Ok(())
}

async fn run() -> Result<()> {
    app::settings::Settings::initialize().await?;

    let builder = tauri_specta::Builder::<tauri::Wry>::new()
        .error_handling(tauri_specta::ErrorHandlingMode::Throw)
        .commands(tauri_specta::collect_commands![
            core::utils::get_disks,
            app::commands::flatten_tree,
            app::commands::toggle_node_expansion,
            app::integration::cli,
            app::integration::register_context_menu,
            app::integration::unregister_context_menu,
            app::integration::elevate,
            app::integration::exit,
            app::integration::set_startup,
            app::integration::remove_startup,
            app::integration::get_accent_color,
            core::commands::install,
            core::commands::uninstall_id,
            core::commands::repair_id,
            core::commands::reinstall_id,
            core::commands::modify_id,
            core::library::open_app,
            core::library::open_contents_folder,
            core::library::open_app_registry,
            app::commands::get_details,
            app::commands::run_installer,
            app::utils::convert_icon_to_base64,
            app::utils::is_file,
            app::utils::check_url,
            core::library::check_for_updates,
            app::commands::build_file_tree,
            core::utils::read_env,
            app::settings::read_settings,
            app::settings::save_settings,
            core::library::load_library,
            core::commands::new_install_config,
            core::library::has_link,
            core::utils::download_file,
            app::utils::infer_source,
        ]);

    #[cfg(debug_assertions)]
    builder
        .export(
            specta_typescript::Typescript::default()
                .bigint(specta_typescript::BigIntExportBehavior::BigInt),
            "../src/lib/bindings.ts",
        )
        .expect("Failed to export typescript bindings");

    tauri::Builder::default()
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);

            let window = app
                .get_webview_window("main")
                .ok_or("Failed to get main window")?;

            app::integration::init_theme(app.handle().clone(), window.clone());

            let args: Vec<String> = std::env::args().collect();
            if !args.contains(&"--silent".to_owned()) {
                window.show()?;
                window.unminimize()?;
                window.set_focus()?;
            }

            Ok(())
        })
        .plugin(tauri_plugin_single_instance::init(move |app, args, _| {
            tokio::spawn(async move {
                app::integration::CHANNEL
                    .0
                    .send(args)
                    .expect("Failed to send args");
            });

            let window = app.get_webview_window("main").expect("no main window");
            window.show().expect("window failed to show");
            window.unminimize().expect("window failed to unminimize");
            window.set_focus().expect("window failed to focus");
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_prevent_default::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .run(tauri::generate_context!())?;
    Ok(())
}

#[derive(Debug, serde::Serialize, specta::Type)]
pub(crate) struct Error {
    message: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl<E: Into<anyhow::Error>> From<E> for Error {
    fn from(err: E) -> Self {
        Error {
            message: err.into().to_string(),
        }
    }
}

pub(crate) type Result<T, E = Error> = std::result::Result<T, E>;

#[macro_export]
macro_rules! err {
    ($($arg:tt)*) => {{
        let anyhow_err = anyhow::anyhow!($($arg)*);
        $crate::Error::from(anyhow_err)
    }};
}

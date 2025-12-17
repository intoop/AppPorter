#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod modules;
pub(crate) mod prelude;

pub(crate) use modules::{integration, interface, settings};
use prelude::*;
use tauri::Manager as _;

#[tokio::main]
async fn main() -> Result<()> {
    if let Err(e) = run().await {
        eprintln!("Application error: {e}");
        integration::exit(1).await?;
    }
    Ok(())
}

async fn run() -> Result<()> {
    settings::Settings::initialize().await?;

    let builder = tauri_specta::Builder::<tauri::Wry>::new()
        .error_handling(tauri_specta::ErrorHandlingMode::Throw)
        .commands(tauri_specta::collect_commands![
            interface::utils::get_disk_list,
            interface::utils::flatten_tree,
            interface::utils::toggle_node_expansion,
            integration::cli,
            integration::register_context_menu,
            integration::unregister_context_menu,
            integration::elevate,
            integration::exit,
            integration::get_accent_color,
            interface::core::operations::install,
            interface::core::operations::uninstall_id,
            interface::core::operations::repair_id,
            interface::core::operations::reinstall_id,
            interface::core::operations::modify_id,
            interface::core::library::open_app,
            interface::core::library::open_contents_folder,
            interface::core::library::open_app_registry,
            interface::utils::get_metadata,
            interface::utils::open_program_from_archive,
            interface::utils::icon_to_base64,
            interface::utils::is_file,
            interface::utils::check_url,
            interface::core::library::check_updates,
            interface::utils::build_file_tree,
            interface::utils::read_env,
            settings::read_settings,
            settings::save_settings,
            interface::core::library::load_library,
            interface::core::operations::new_install_config,
            interface::core::library::has_link,
            interface::utils::download_from_url,
            interface::utils::infer_source,
            interface::core::preferences::read_preferences,
            interface::core::preferences::save_preferences,
        ]);

    #[cfg(debug_assertions)]
    if let Err(e) = builder.export(
        specta_typescript::Typescript::default()
            .bigint(specta_typescript::BigIntExportBehavior::BigInt),
        "../src-ui/src/lib/bindings.ts",
    ) {
        eprintln!("Failed to export typescript bindings: {e}");
    }

    tauri::Builder::default()
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);

            let window = app
                .get_webview_window("main")
                .ok_or("Failed to get main window")?;

            integration::init_theme(app.handle().clone(), &window);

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
                if let Err(err) = integration::CHANNEL.0.send(args) {
                    eprintln!("Failed to send args: {err}");
                }
            });

            if let Some(window) = app.get_webview_window("main") {
                if let Err(err) = window.show() {
                    eprintln!("window failed to show: {err}");
                }
                if let Err(err) = window.unminimize() {
                    eprintln!("window failed to unminimize: {err}");
                }
                if let Err(err) = window.set_focus() {
                    eprintln!("window failed to focus: {err}");
                }
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_prevent_default::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--silent"]),
        ))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .run(tauri::generate_context!())?;
    Ok(())
}

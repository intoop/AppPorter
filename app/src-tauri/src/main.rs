#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![warn(unused_crate_dependencies)]

mod modules;
pub(crate) mod prelude;

pub(crate) use modules::*;
use prelude::*;
use tauri::Manager;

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
            integration::set_startup,
            integration::remove_startup,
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

            integration::init_theme(app.handle().clone(), window.clone());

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
                integration::CHANNEL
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

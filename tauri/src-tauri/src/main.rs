#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
pub(crate) mod prelude;

use appporter_app::{integration::theme, settings};
use appporter_core::{library, porter};
use appporter_utils::config_file::ConfigFile as _;
use commands::error::CommandError;
use prelude::*;
use tauri::Manager as _;
use tauri_plugin_autostart::ManagerExt as _;

use crate::commands::{core, services, utils};

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    if let Err(e) = run().await {
        eprintln!("Application error: {e}");
        let _ = services::integration::exit(1).await;
    }
    Ok(())
}

async fn run() -> Result<()> {
    settings::Settings::initialize().await.map_cmd_err()?;
    library::database::AppDatabase::global()
        .await
        .map_cmd_err()?
        .index_apps()
        .await
        .map_cmd_err()?;
    let exe_path = std::env::current_exe()
        .map_err(|e| CommandError::Other(format!("Failed to get executable path: {e}")))
        .map_cmd_err()?;
    let exe_parent = exe_path
        .parent()
        .ok_or_else(|| CommandError::Other("Executable has no parent directory".to_owned()))
        .map_cmd_err()?;
    let porters_path = exe_parent.join("porters");
    let porters_path_str = porters_path
        .to_str()
        .ok_or_else(|| CommandError::Other("Porters path contains invalid UTF-8".to_owned()))
        .map_cmd_err()?;

    porter::database::PorterDatabase::global()
        .await
        .map_cmd_err()?
        .index_porters(porters_path_str)
        .await
        .map_cmd_err()?;

    let builder = tauri_specta::Builder::<tauri::Wry>::new()
        .error_handling(tauri_specta::ErrorHandlingMode::Throw)
        .commands(tauri_specta::collect_commands![
            core::library::get_libraries,
            core::library::get_all_apps,
            core::moderator::moderator,
            core::porter::execute_operation,
            core::porter::plan_porter_install,
            core::porter::get_all_porter_metadata,
            core::porter::get_porter_entries,
            core::porter::get_porter_select,
            core::porter::get_porter_config,
            core::preferences::read_preferences,
            core::preferences::save_preferences,
            services::integration::cli,
            services::integration::elevate,
            services::integration::exit,
            services::integration::get_accent_color,
            services::integration::register_context_menu,
            services::integration::unregister_context_menu,
            services::settings::read_settings,
            services::settings::save_settings,
            utils::build_file_tree,
            utils::check_url,
            utils::download_from_url,
            utils::flatten_tree,
            utils::get_disk_list,
            utils::get_metadata,
            utils::icon_to_base64,
            utils::is_file,
            utils::open_program_from_archive,
            utils::toggle_node_expansion,
        ]);

    #[cfg(debug_assertions)]
    if let Err(e) = builder.export(
        specta_typescript::Typescript::default()
            .header("/* eslint-disable */\n// @ts-nocheck\n")
            .formatter(|file| match std::fs::canonicalize(file) {
                Ok(path) => std::process::Command::new("cmd")
                    .arg("/C")
                    .arg("pnpm")
                    .arg("prettier")
                    .arg("--write")
                    .arg(path)
                    .output()
                    .map(|_| ())
                    .map_err(std::io::Error::other),
                Err(e) => Err(e),
            })
            .bigint(specta_typescript::BigIntExportBehavior::BigInt),
        "../src/lib/bindings.ts",
    ) {
        eprintln!("Failed to export typescript bindings: {e}");
    }

    tauri::Builder::default()
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);

            let app_handle = app.handle();

            tokio::spawn({
                let app_handle = app_handle.clone();

                async move {
                    let autostart_manager = app_handle.autolaunch();

                    if let Ok(is_enabled) = autostart_manager.is_enabled()
                        && let Ok(settings) = settings::Settings::read().await
                        && is_enabled != settings.auto_startup
                    {
                        if settings.auto_startup {
                            let _ = autostart_manager.enable();
                        } else {
                            let _ = autostart_manager.disable();
                        }
                    }
                }
            });

            tokio::spawn(services::integration::cli(app_handle.clone()));

            let window = app
                .get_webview_window("main")
                .ok_or("Failed to get main window")?;

            if let Ok(native) = window.hwnd() {
                let (tx, mut rx) = tokio::sync::mpsc::channel(100);

                let app_handle = app_handle.clone();

                tokio::spawn(async move {
                    while let Some(color) = rx.recv().await {
                        let _ = app_handle.emit("theme-color-changed", color);
                    }
                });

                theme::init_theme(native.0, OptionalSender(Some(tx)));
            }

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
                if let Err(err) = appporter_app::integration::cli::CHANNEL.0.send(args) {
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
        .run(tauri::generate_context!())
        .map_err(|e| Box::new(CommandError::Other(e.to_string())))?;
    Ok(())
}

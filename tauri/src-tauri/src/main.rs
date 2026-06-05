#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod commands;
pub(crate) mod error;
pub(crate) mod prelude;

use appporter_app::settings;
use appporter_utils::config_file::ConfigFile as _;
use prelude::*;
use tauri::Manager as _;
use tauri_plugin_autostart::ManagerExt as _;

use crate::{
    commands::app,
    error::{MapTauriAppError as _, OptionTauriAppError as _, TauriAppError, TauriAppResult},
};

#[tokio::main]
async fn main() -> TauriAppResult<()> {
    appporter_app::tracing::init()?;

    if let Err(e) = run().await {
        tracing::error!(error = %e, "application error");

        if let Err(err) = app::exit(1).await {
            tracing::error!(error = %err, "failed to exit application");
        }
    }

    Ok(())
}

async fn run() -> TauriAppResult<()> {
    if let Err(err) = settings::Settings::initialize().await {
        tracing::error!(error = %err, "failed to initialize settings");
    }

    let builder = commands::build();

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
        tracing::error!(error = %e, "failed to export typescript bindings");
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

            tokio::spawn(app::cli(app_handle.clone()));

            let window = app
                .get_webview_window("main")
                .ok_code(TauriAppError::MainWindowNotFound)?;

            #[cfg(windows)]
            {
                if let Ok(native) = window.hwnd() {
                    let (tx, mut rx) = tokio::sync::watch::channel(Some(String::new()));

                    let app_handle = app_handle.clone();

                    tokio::spawn(async move {
                        while rx.changed().await.is_ok() {
                            let color = rx.borrow().clone();
                            if let Err(err) = app_handle.emit("theme-color-changed", color) {
                                tracing::error!(error = %err, "failed to emit theme color change");
                            }
                        }
                    });

                    appporter_app::integration::windows::theme::init_theme(
                        native.0,
                        OptionalSender(Some(tx)),
                    );
                }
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
                if let Err(err) = appporter_app::cli::CHANNEL.0.send(args) {
                    tracing::error!(error = %err, "failed to send args");
                }
            });

            if let Some(window) = app.get_webview_window("main") {
                if let Err(err) = window.show() {
                    tracing::error!(error = %err, "window failed to show");
                }
                if let Err(err) = window.unminimize() {
                    tracing::error!(error = %err, "window failed to unminimize");
                }
                if let Err(err) = window.set_focus() {
                    tracing::error!(error = %err, "window failed to focus");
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
        .unknown()?;
    Ok(())
}

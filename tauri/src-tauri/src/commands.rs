#![allow(clippy::needless_pass_by_value)]
pub(crate) mod app;
pub(crate) mod core;
pub(crate) mod utils;
use crate::prelude::*;

#[allow(unused_parens)]
#[command(async)]
#[specta]
fn export_types(
    _types: (
        appporter_core::porter::Config,
        appporter_core::draft::ConfigPagePayload,
    ),
) {
}

macro_rules! universal_commands {
    ($($platform_command:ident $(:: $platform_command_segment:ident)*),* $(,)?) => {
        tauri_specta::Builder::<tauri::Wry>::new()
            .error_handling(tauri_specta::ErrorHandlingMode::Throw)
            .commands(tauri_specta::collect_commands!(
                export_types,
                core::app::init_app_database,
                core::draft::draft_config,
                core::draft::plan_operation,
                core::inputs::get_input_value,
                core::inputs::get_matching_porters,
                core::porter::index_porters,
                core::porter::get_all_porter_manifests,
                core::operation::execute_operation,
                core::preferences::read_preferences,
                core::preferences::save_preferences,
                app::cli,
                app::exit,
                app::read_settings,
                app::save_settings,
                utils::check_url,
                utils::download_from_url,
                utils::is_file,
                $($platform_command $(:: $platform_command_segment)*,)*
            ))
    };
}

#[cfg(not(windows))]
pub(super) fn build() -> tauri_specta::Builder<tauri::Wry> {
    universal_commands!()
}

#[cfg(windows)]
pub(super) fn build() -> tauri_specta::Builder<tauri::Wry> {
    universal_commands!(
        app::windows::elevate,
        app::windows::get_accent_color,
        app::windows::register_context_menu,
        app::windows::unregister_context_menu,
        utils::windows::build_file_tree,
        utils::windows::flatten_tree,
        utils::windows::get_disk_list,
        utils::windows::get_file_metadata,
        utils::windows::icon_to_base64,
        utils::windows::open_program_from_archive,
        utils::windows::toggle_node_expansion,
    )
}

pub(crate) async fn forward_channel<
    T1: 'static + Clone + Send + AsRef<str> + Sync,
    T2: 'static + Clone + Send + serde::Serialize + Sync,
>(
    app_handle: AppHandle,
) -> OptionalSender<(T1, T2)> {
    let (tx, mut rx) = OptionalSender::<(T1, T2)>::new_none();

    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let event_name = msg.0.as_ref().to_owned();
            if let Err(err) = app_handle.emit(&event_name, msg.1) {
                tracing::error!(error = %err, event_name = %event_name, "failed to emit event");
            }
        }
    });

    tx
}

pub(crate) async fn forward_channel_with_name<
    T: 'static + Clone + Send + serde::Serialize + Sync,
>(
    app_handle: AppHandle,
    event_name: String,
) -> OptionalSender<T> {
    let (tx, mut rx) = OptionalSender::<T>::new_none();

    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if let Err(err) = app_handle.emit(&event_name, msg) {
                tracing::error!(error = %err, event_name = %event_name, "failed to emit event");
            }
        }
    });

    tx
}

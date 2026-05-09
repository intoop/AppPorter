#![allow(clippy::needless_pass_by_value)]
pub(crate) mod app;
pub(crate) mod core;
pub(crate) mod error;
pub(crate) mod utils;
use crate::prelude::*;

macro_rules! universal_commands {
    ($($platform_command:ident $(:: $platform_command_segment:ident)*),* $(,)?) => {
        tauri_specta::Builder::<tauri::Wry>::new()
            .error_handling(tauri_specta::ErrorHandlingMode::Throw)
            .commands(tauri_specta::collect_commands![
                core::draft::list_drafts,
                core::draft::add_drafts,
                core::draft::update_drafts,
                core::draft::remove_drafts,
                core::entry::get_entry_input,
                core::entry::get_matching_porters,
                core::library::get_libraries,
                core::library::get_all_apps,
                core::porter::get_all_porter_metadata,
                core::porter::set_current_porter,
                core::porter::porter_select,
                core::porter::get_porter_config,
                core::porter::plan_porter_install,
                core::operation::execute_operation,
                core::preferences::read_preferences,
                core::preferences::save_preferences,
                app::integration::cli,
                app::integration::exit,
                app::settings::read_settings,
                app::settings::save_settings,
                utils::check_url,
                utils::download_from_url,
                utils::is_file,
                $($platform_command $(:: $platform_command_segment)*,)*
            ])
    };
}

#[cfg(not(windows))]
pub(super) fn build() -> tauri_specta::Builder<tauri::Wry> {
    universal_commands![]
}

#[cfg(windows)]
pub(super) fn build() -> tauri_specta::Builder<tauri::Wry> {
    universal_commands![
        app::integration::windows::elevate,
        app::integration::windows::get_accent_color,
        app::integration::windows::register_context_menu,
        app::integration::windows::unregister_context_menu,
        utils::windows::build_file_tree,
        utils::windows::flatten_tree,
        utils::windows::get_disk_list,
        utils::windows::get_metadata,
        utils::windows::icon_to_base64,
        utils::windows::open_program_from_archive,
        utils::windows::toggle_node_expansion,
    ]
}

pub(crate) async fn forward_channel<
    T1: 'static + Send + AsRef<str>,
    T2: 'static + Clone + Send + serde::Serialize,
>(
    app_handle: AppHandle,
) -> Result<OptionalSender<(T1, T2)>> {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<(T1, T2)>(100);

    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let _ = app_handle.emit(msg.0.as_ref(), msg.1);
        }
    });

    Ok(OptionalSender(Some(tx)))
}

pub(crate) async fn forward_channel_with_name<T: 'static + Clone + Send + serde::Serialize>(
    app_handle: AppHandle,
    event_name: String,
) -> Result<OptionalSender<T>> {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<T>(100);

    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let _ = app_handle.emit(&event_name, msg);
        }
    });

    Ok(OptionalSender(Some(tx)))
}

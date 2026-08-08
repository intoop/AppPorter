#![allow(clippy::needless_pass_by_value)]
pub(crate) mod app;
pub(crate) mod core;
pub(crate) mod utils;
#[cfg(windows)]
pub(crate) mod windows_utils;

use crate::prelude::*;

#[allow(unused_parens)]
#[command(async)]
#[specta]
fn export_types(
    _types: (
        appporter_core::plugin::Config,
        appporter_core::operation::draft::ConfigPagePayload,
    ),
) {
}

macro_rules! universal_commands {
    ($($platform_command:ident $(:: $platform_command_segment:ident)*),* $(,)?) => {
        tauri_specta::Builder::<tauri::Wry>::new()
            .error_handling(tauri_specta::ErrorHandlingMode::Throw)
            .commands(tauri_specta::collect_commands!(
                export_types,
                core::instance::init_instance_database,
                core::draft::draft_config,
                core::draft::plan_operation,
                core::input::get_input_value,
                core::input::get_matching_porters,
                core::porter::index_porters,
                core::porter::get_all_porter_manifests,
                core::operation::execute_operation,
                core::preferences::read_preferences,
                core::preferences::save_preferences,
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
        windows_utils::build_file_tree,
        windows_utils::flatten_tree,
        windows_utils::get_disk_list,
        windows_utils::get_file_metadata,
        windows_utils::icon_to_base64,
        windows_utils::open_program_from_archive,
        windows_utils::toggle_node_expansion,
    )
}

#[cfg(debug_assertions)]
pub(super) fn export_bindings(builder: &tauri_specta::Builder<tauri::Wry>) {
    let bindings_path = Path::new("../src/lib/bindings.ts");

    if let Err(e) = {
        builder.export(
            specta_typescript::Typescript::default()
                .header("/* eslint-disable */\n// @ts-nocheck\n")
                .bigint(specta_typescript::BigIntExportBehavior::BigInt),
            bindings_path,
        )
    } {
        tracing::error!(error = %e, "failed to export typescript bindings");
    }

    appporter_utils::export::fmt(bindings_path);
}

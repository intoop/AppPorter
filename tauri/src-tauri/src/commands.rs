#![allow(clippy::needless_pass_by_value)]
pub(crate) mod app;
pub(crate) mod core;
pub(crate) mod utils;

use crate::prelude::*;

#[allow(unused_parens)]
#[command(async)]
#[specta]
fn export_types(_types: ()) {}

macro_rules! universal_commands {
    ($($platform_command:ident $(:: $platform_command_segment:ident)*),* $(,)?) => {
        tauri_specta::Builder::<tauri::Wry>::new()
            .error_handling(tauri_specta::ErrorHandlingMode::Throw)
            .commands(tauri_specta::collect_commands!(
                export_types,
                core::instance::init_instance_database,
                core::input::get_input_value,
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
        app::windows::get_accent_color,
        app::windows::register_context_menu,
        app::windows::unregister_context_menu,
        utils::windows::build_file_tree,
        utils::windows::flatten_tree,
        utils::windows::get_file_metadata,
        utils::windows::icon_to_base64,
        utils::windows::open_program_from_archive,
        utils::windows::toggle_node_expansion,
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

    fmt(bindings_path);
}

#[cfg(debug_assertions)]
#[allow(clippy::unwrap_used)]
fn fmt(path: &Path) {
    nullable_to_optional(path).unwrap();

    let mut command = if cfg!(windows) {
        let mut command = std::process::Command::new("cmd");
        command.arg("/C").arg("pnpm");
        command
    } else {
        std::process::Command::new("pnpm")
    };

    command
        .arg("prettier")
        .arg("--write")
        .arg(path)
        .output()
        .map(|_| ())
        .map_err(std::io::Error::other)
        .unwrap();
}

#[cfg(debug_assertions)]
#[allow(clippy::unwrap_used)]
fn nullable_to_optional(path: &Path) -> std::io::Result<()> {
    let mut content = std::fs::read_to_string(path)?;
    let mut search_start = 0;

    while let Some(relative_null_start) = content[search_start..].find("| null") {
        let null_start = search_start + relative_null_start;
        let line_start = content[..null_start]
            .rfind('\n')
            .map_or(0, |index| index + 1);

        if let Some(relative_colon_index) = content[line_start..null_start].rfind(':') {
            let colon_index = line_start + relative_colon_index;
            let before_colon = &content[line_start..colon_index];

            if before_colon.ends_with(')') || before_colon.chars().rev().nth(1) == Some(')') {
                search_start = null_start + "| null".len();
                continue;
            }

            content.replace_range(colon_index..=colon_index, "?:");
            let shifted_null_start = null_start + 1;
            content.replace_range(shifted_null_start..shifted_null_start + "| null".len(), "");
            search_start = shifted_null_start;
        } else {
            search_start = null_start + "| null".len();
        }
    }

    std::fs::write(path, content)
}

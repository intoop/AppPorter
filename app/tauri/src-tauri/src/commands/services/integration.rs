use app_porter_app_services::integration::{cli, context_menu, elevate, exit, theme};

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) fn register_context_menu() -> Result<()> {
    context_menu::register().map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) fn unregister_context_menu() -> Result<()> {
    context_menu::unregister().map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn elevate(revert: bool) -> Result<()> {
    elevate::elevate(revert).await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn exit(code: i32) -> Result<()> {
    exit::exit(code).await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn cli(app_handle: AppHandle) -> Result<()> {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<(String, Vec<String>)>(100);

    tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            let _ = app_handle.emit(&progress.0, progress.1);
        }
    });

    cli::cli(&OptionalSender(Some(tx))).await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn get_accent_color() -> Result<String> {
    theme::get_accent_color().map_cmd_err()
}

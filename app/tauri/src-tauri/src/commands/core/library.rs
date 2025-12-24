use app_porter_core::library::{Library, LibraryApp, update};

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn check_updates() -> Result<()> {
    update::check().await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn open_app(app: LibraryApp) -> Result<()> {
    app.open_app().await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn open_contents_folder(app: LibraryApp) -> Result<()> {
    app.open_contents_folder().await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn open_app_registry(app: LibraryApp) -> Result<()> {
    app.open_registry().await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn load_library() -> Result<Library> {
    Library::load().await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn has_link(url: &str) -> Result<bool> {
    Ok(Library::load().await.map_cmd_err()?.has_link(url))
}

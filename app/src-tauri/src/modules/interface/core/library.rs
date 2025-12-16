use app_porter_core::library::{Library, LibraryApp, update};

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn check_updates() -> Result<()> {
    update::check().await
}

#[command(async)]
#[specta]
pub(crate) async fn open_app(app: LibraryApp) -> Result<()> {
    app.open_app().await?;
    Ok(())
}

#[command(async)]
#[specta]
pub(crate) async fn open_contents_folder(app: LibraryApp) -> Result<()> {
    app.open_contents_folder().await?;
    Ok(())
}

#[command(async)]
#[specta]
pub(crate) async fn open_app_registry(app: LibraryApp) -> Result<()> {
    app.open_registry().await?;
    Ok(())
}

#[command(async)]
#[specta]
pub(crate) async fn load_library() -> Result<Library> {
    Library::load().await
}

#[command(async)]
#[specta]
pub(crate) async fn has_link(url: &str) -> Result<bool> {
    Ok(Library::load().await?.has_link(url))
}

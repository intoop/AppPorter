use app_porter_core::{
    library::{Library, LibraryApp},
    operations,
};

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn uninstall_id(id: &str) -> Result<()> {
    let library = Library::load().await.map_cmd_err()?;
    let lib_app = library.get_app(id).map_cmd_err()?;

    operations::uninstall(lib_app).await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn repair_id(id: &str) -> Result<()> {
    let library = Library::load().await.map_cmd_err()?;
    let lib_app = library.get_app(id).map_cmd_err()?;

    operations::repair(lib_app.clone()).await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn reinstall_id(
    id: &str,
    source: app_porter_utils::validation::InstallSource,
    app_handle: AppHandle,
) -> Result<()> {
    let library = Library::load().await.map_cmd_err()?;
    let lib_app = library.get_app(id).map_cmd_err()?;

    let (tx, mut rx) = tokio::sync::mpsc::channel(100);

    tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            let _ = app_handle.emit("reinstall-progress", progress);
        }
    });

    operations::reinstall(lib_app.clone(), source, &OptionalSender(Some(tx)))
        .await
        .map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn modify_id(new_lib_app: LibraryApp, id: &str) -> Result<()> {
    let library = Library::load().await.map_cmd_err()?;
    let old_lib_app = library.get_app(id).map_cmd_err()?;

    operations::modify(new_lib_app, old_lib_app)
        .await
        .map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn new_install_config() -> Result<operations::InstallConfig> {
    operations::InstallConfig::new().await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn install(
    config: operations::InstallConfig,
    app_handle: AppHandle,
) -> Result<LibraryApp> {
    let (tx, mut rx) = tokio::sync::mpsc::channel(100);

    tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            let _ = app_handle.emit("install-progress", progress);
        }
    });

    operations::install(config, &OptionalSender(Some(tx)))
        .await
        .map_cmd_err()
}

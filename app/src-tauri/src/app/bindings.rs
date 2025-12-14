use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn read_env() -> Result<crate::core::utils::env::Env> {
    crate::core::utils::env::Env::read().await
}

#[command(async)]
#[specta]
pub(crate) async fn download_from_url(url: &str, app_handle: AppHandle) -> Result<PathBuf> {
    let (tx, mut rx) = tokio::sync::mpsc::channel(100);

    tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            let _ = app_handle.emit("download-progress", progress);
        }
    });

    crate::core::utils::download::from_url(url, OptionalSender(Some(tx))).await
}

#[command(async)]
#[specta]
pub(crate) async fn get_disk_list() -> Result<Vec<crate::core::utils::disk::Disk>> {
    crate::core::utils::disk::get_list().await
}

#[command(async)]
#[specta]
pub(crate) async fn check_update() -> Result<()> {
    crate::core::library::check().await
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
pub(crate) async fn uninstall_id(id: &str) -> Result<()> {
    let library = Library::load().await?;
    let lib_app = library.get_app(id).await?;

    crate::core::commands::uninstall(lib_app).await
}

#[command(async)]
#[specta]
pub(crate) async fn repair_id(id: &str) -> Result<()> {
    let library = Library::load().await?;
    let lib_app = library.get_app(id).await?;

    crate::core::commands::repair(lib_app.clone()).await
}

#[command(async)]
#[specta]
pub(crate) async fn reinstall_id(
    id: &str,
    source: super::utils::InstallSource,
    app_handle: AppHandle,
) -> Result<()> {
    let library = Library::load().await?;
    let lib_app = library.get_app(id).await?;

    crate::core::commands::reinstall(lib_app.clone(), source, app_handle).await
}

#[command(async)]
#[specta]
pub(crate) async fn modify_id(new_lib_app: LibraryApp, id: &str) -> Result<()> {
    let library = Library::load().await?;
    let old_lib_app = library.get_app(id).await?;

    crate::core::commands::modify(new_lib_app, old_lib_app).await
}

#[command(async)]
#[specta]
pub(crate) async fn new_install_config() -> Result<crate::core::commands::InstallConfig> {
    let config = crate::core::commands::InstallConfig::new()
        .await
        .context("Failed to create new install config")?;
    Ok(config)
}

#[command(async)]
#[specta]
pub(crate) async fn install(
    config: crate::core::commands::InstallConfig,
    app_handle: AppHandle,
) -> Result<LibraryApp> {
    let (tx, mut rx) = tokio::sync::mpsc::channel(100);

    tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            let _ = app_handle.emit("install-progress", progress);
        }
    });

    crate::core::commands::install(config, OptionalSender(Some(tx))).await
}

#[command(async)]
#[specta]
pub(crate) async fn load_library() -> Result<Library> {
    Library::load().await
}

#[command(async)]
#[specta]
pub(crate) async fn has_link(url: &str) -> Result<bool> {
    Ok(Library::load().await?.has_link(url).await)
}

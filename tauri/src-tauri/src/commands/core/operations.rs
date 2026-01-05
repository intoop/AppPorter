use appporter_core::{
    library::{Library, LibraryApp},
    source::{OperationType, PortableApps, Source as _},
};
use appporter_utils::validation::InstallSource;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn uninstall_id(id: &str) -> Result<()> {
    let library = Library::load().await.map_cmd_err()?;
    let lib_app = library.get_app(id).map_cmd_err()?;

    let source = PortableApps {
        lib_app,
        source: InstallSource::default(),
    };

    source
        .execute(OperationType::Uninstall, None, None.into())
        .await
        .map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn repair_id(id: &str) -> Result<()> {
    let library = Library::load().await.map_cmd_err()?;
    let lib_app = library.get_app(id).map_cmd_err()?;

    let source = PortableApps {
        lib_app,
        source: InstallSource::default(),
    };

    source
        .execute(OperationType::Repair, None, None.into())
        .await
        .map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn reinstall_id(
    id: &str,
    source: InstallSource,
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

    let source = PortableApps { lib_app, source };

    source
        .execute(OperationType::Reintegrate, None, OptionalSender(Some(tx)))
        .await
        .map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn modify_id(new_lib_app: LibraryApp, id: &str) -> Result<()> {
    let library = Library::load().await.map_cmd_err()?;
    let old_lib_app = library.get_app(id).map_cmd_err()?;

    let old_source = PortableApps {
        lib_app: old_lib_app,
        source: InstallSource::default(),
    };
    let new_source = PortableApps {
        lib_app: new_lib_app,
        source: InstallSource::default(),
    };

    new_source
        .execute(OperationType::Modify, Some(&old_source), None.into())
        .await
        .map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn new_install_config() -> Result<PortableApps> {
    Ok(PortableApps {
        lib_app: LibraryApp::new().await.map_cmd_err()?,
        source: InstallSource::default(),
    })
}

#[command(async)]
#[specta]
pub(crate) async fn install(config: PortableApps, app_handle: AppHandle) -> Result<LibraryApp> {
    let (tx, mut rx) = tokio::sync::mpsc::channel(100);

    tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            let _ = app_handle.emit("install-progress", progress);
        }
    });

    let lib_app = config.lib_app.clone();

    config
        .execute(OperationType::Install, None, OptionalSender(Some(tx)))
        .await
        .map_cmd_err()?;

    Ok(lib_app)
}

use super::utils::*;
use crate::{
    app::utils::InstallSource,
    core::{library::OperationStatus, utils::extract_archive_files},
    prelude::*,
};

#[command(async)]
#[specta]
pub(crate) async fn reinstall_id(
    id: &str,
    source: InstallSource,
    app_handle: AppHandle,
) -> Result<()> {
    let library = Library::load().await?;
    let lib_app = library.get_app(id).await?;

    reinstall(lib_app.clone(), source, app_handle).await
}

pub(crate) async fn reinstall(
    lib_app: LibraryApp,
    source: InstallSource,
    app_handle: AppHandle,
) -> Result<()> {
    ensure_clean_dir(&lib_app.backup_path).await?;

    let backup_manifest_path = lib_app.backup_path.join("manifest_backup.json");
    fs::write(
        &backup_manifest_path,
        serde_json::to_string_pretty(&lib_app.app)?,
    )
    .await?;

    if lib_app.contents_path.exists() {
        copy_dir_recursive(
            lib_app.contents_path.clone(),
            lib_app.backup_path.join("contents"),
        )
        .await?;
    }

    let mut lib_app_with_status = lib_app.clone();
    lib_app_with_status.app.operation_status = Some(OperationStatus::Reinstalling);
    lib_app_with_status.update_manifest().await?;

    match reinstall_process(lib_app.clone(), source, app_handle).await {
        Ok(_) => {
            let _ = cleanup_dir(&lib_app.backup_path).await;
            Ok(())
        }
        Err(err) => {
            let _ = cleanup_dir(&lib_app.temp_path).await;

            if lib_app.backup_path.join("contents").exists() {
                if lib_app.contents_path.exists() {
                    let _ = fs::remove_dir_all(&lib_app.contents_path).await;
                }
                let _ = fs::rename(
                    &lib_app.backup_path.join("contents"),
                    &lib_app.contents_path,
                )
                .await;
            }

            let mut lib_app = lib_app.clone();
            lib_app.app.operation_status = None;
            let _ = lib_app.update_manifest().await;

            Err(err)
        }
    }
}

async fn reinstall_process(
    mut lib_app: LibraryApp,
    source: InstallSource,
    app_handle: AppHandle,
) -> Result<()> {
    app_handle.emit("reinstall_progress", 1)?;

    if lib_app.contents_path.exists() {
        let temp_old_path = lib_app.backup_path.join("contents_old");
        fs::rename(&lib_app.contents_path, &temp_old_path).await?;
    }

    ensure_clean_dir(&lib_app.temp_path).await?;

    match source {
        InstallSource::Executable(ref path) => {
            let file_name = path
                .file_name()
                .ok_or_else(|| anyhow::anyhow!("Invalid executable path"))?;
            let target_path = lib_app.temp_path.join(file_name);
            fs::copy(path, &target_path).await?;
        }
        InstallSource::Archive(ref source_config) => {
            extract_archive_files(
                source_config.path.to_string_lossy().as_ref(),
                &lib_app.temp_path,
                Some(&app_handle),
                lib_app.app.archive_password.as_deref(),
                "reinstall_progress",
            )
            .await?;
        }
        InstallSource::Folder(ref source_config) => {
            let source_path = PathBuf::from(&source_config.path);
            let mut entries = fs::read_dir(&source_path).await?;

            while let Some(entry) = entries.next_entry().await? {
                let source = entry.path();
                let target = lib_app.temp_path.join(entry.file_name());

                if source.is_dir() {
                    copy_dir_recursive(source.to_path_buf(), target.to_path_buf()).await?;
                } else {
                    fs::copy(&source, &target).await?;
                }
            }
        }
    }

    app_handle.emit("reinstall_progress", 99)?;

    fs::rename(&lib_app.temp_path, &lib_app.contents_path).await?;

    app_handle.emit("reinstall_progress", 100)?;

    if let Err(repair_err) = super::repair(lib_app.clone()).await {
        if lib_app.backup_path.join("contents").exists() {
            if lib_app.contents_path.exists() {
                let _ = fs::remove_dir_all(&lib_app.contents_path).await;
            }
            let _ = fs::rename(
                &lib_app.backup_path.join("contents"),
                &lib_app.contents_path,
            )
            .await;
        }
        return Err(repair_err);
    }

    lib_app.app.operation_status = None;
    lib_app.update_manifest().await?;

    cleanup_dir(&lib_app.backup_path).await?;

    app_handle.emit("reinstall_progress", 101)?;

    Ok(())
}

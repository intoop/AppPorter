use crate::configs::library::*;
use crate::operations::install::flatten_nested_folders;
use crate::operations::{extract_archive_files, repair_app};
use anyhow::{Result, anyhow};
use fs_extra::dir::move_dir;
use tokio::fs;

pub async fn reinstall_app(id: &str, zip_path: &str) -> Result<()> {
    let library = Library::load().await?;
    let package = library
        .get_package(id)
        .await
        .ok_or(anyhow!("Package with ID {} not found", id))?;

    match package.package.clone() {
        Package::App(app) => {
            let install_path = &package.library_path.join(&app.id);
            let contents_path = &install_path.join("Contents");

            let temp_dir = std::env::temp_dir()
                .join("PackPorter")
                .join("Reinstall")
                .join(app.id);

            tokio::fs::create_dir_all(&temp_dir).await?;
            extract_archive_files(
                zip_path,
                &temp_dir,
                None,
                app.archive_password.as_deref(),
                "",
            )
            .await?;

            flatten_nested_folders(&temp_dir, None).await?;

            fs::create_dir_all(contents_path).await?;
            move_dir(
                &temp_dir,
                &contents_path,
                &fs_extra::dir::CopyOptions::new()
                    .overwrite(true)
                    .content_only(true),
            )?;
        }
        Package::Tool(tool) => {
            let install_path = &package.library_path.join(&tool.id);
            let contents_path = &install_path.join("Contents");

            let temp_dir = std::env::temp_dir()
                .join("PackPorter")
                .join("Reinstall")
                .join(tool.id);

            tokio::fs::create_dir_all(&temp_dir).await?;
            extract_archive_files(
                zip_path,
                &temp_dir,
                None,
                tool.archive_password.as_deref(),
                "",
            )
            .await?;

            flatten_nested_folders(&temp_dir, None).await?;

            fs::create_dir_all(contents_path).await?;
            move_dir(
                &temp_dir,
                &contents_path,
                &fs_extra::dir::CopyOptions::new()
                    .overwrite(true)
                    .content_only(true),
            )?;
        }
    }

    repair_app(id).await?;

    Ok(())
}

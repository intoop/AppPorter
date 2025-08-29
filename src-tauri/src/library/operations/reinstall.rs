use crate::operations::extract_archive_files;
use crate::prelude::*;
use fs_extra::dir::move_dir;

pub async fn reinstall(id: &str, zip_path: &str) -> Result<()> {
    let library = Library::load().await?;
    let package = library
        .get_package(id)
        .await
        .ok_or(anyhow!("Package with ID {} not found", id))?;

    let pkg = &package.package;
    let install_path = &package.library_path.join(&pkg.id);
    let contents_path = &install_path.join("Contents");

    let temp_dir = std::env::temp_dir()
        .join("PackPorter")
        .join("Reinstall")
        .join(&pkg.id);

    fs::create_dir_all(&temp_dir).await?;
    extract_archive_files(
        zip_path,
        &temp_dir,
        None,
        pkg.archive_password.as_deref(),
        "",
    )
    .await?;

    super::flatten_nested_folders(&temp_dir, None).await?;

    fs::create_dir_all(contents_path).await?;
    move_dir(
        &temp_dir,
        contents_path,
        &fs_extra::dir::CopyOptions::new()
            .overwrite(true)
            .content_only(true),
    )?;

    super::repair(id).await?;

    Ok(())
}

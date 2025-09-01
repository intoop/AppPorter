use crate::operations::extract_archive_files;
use crate::prelude::*;
use fs_extra::dir::move_dir;

pub async fn reinstall(id: &str, archive_path: &str) -> Result<()> {
    let library = Library::load().await?;
    let lib_app = library
        .get_app(id)
        .await
        .ok_or(anyhow!("App with ID {} not found", id))?;

    let temp_dir = std::env::temp_dir()
        .join("AppPorter")
        .join("Reinstall")
        .join(&lib_app.app.id);

    fs::create_dir_all(&temp_dir).await?;
    extract_archive_files(
        archive_path,
        &temp_dir,
        None,
        lib_app.app.archive_password.as_deref(),
        "",
    )
    .await?;

    super::flatten_nested_folders(&temp_dir, None).await?;

    fs::create_dir_all(&lib_app.contents_path).await?;
    move_dir(
        &temp_dir,
        lib_app.contents_path,
        &fs_extra::dir::CopyOptions::new()
            .overwrite(true)
            .content_only(true),
    )?;

    super::repair(id).await?;

    Ok(())
}

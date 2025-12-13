use std::io::Write;

use crate::prelude::*;

pub(crate) fn write(path: &Path, content: &[u8]) -> Result<()> {
    let parent_path = path.parent().ok_or_else(|| err!("Invalid path"))?;

    let temp = tempfile::NamedTempFile::new_in(parent_path)?;

    temp.as_file().write_all(content)?;

    temp.as_file().sync_all()?;

    temp.persist(path)?;

    Ok(())
}

pub(crate) async fn async_write(path: &Path, content: &[u8]) -> Result<()> {
    let path = path.to_path_buf();
    let content = content.to_vec();
    tokio::task::spawn_blocking(move || {
        write(&path, &content)?;
        Ok(())
    })
    .await?
}

pub fn copy(from: &Path, to: &Path) -> Result<()> {
    let parent_path = to.parent().ok_or_else(|| err!("Invalid path"))?;

    let temp_file = tempfile::NamedTempFile::new_in(parent_path)?;

    let temp_path = temp_file.into_temp_path();

    std::fs::copy(from, &temp_path)?;

    let file = std::fs::File::open(&temp_path)?;
    file.sync_all()?;

    temp_path.persist(to).map_err(|e| e.error)?;

    Ok(())
}

pub(crate) async fn async_copy(src: &Path, dst: &Path) -> Result<()> {
    let src = src.to_path_buf();
    let dst = dst.to_path_buf();
    tokio::task::spawn_blocking(move || {
        copy(&src, &dst)?;
        Ok(())
    })
    .await?
}

pub(crate) fn move_dir(src: &Path, dst: &Path) -> Result<()> {
    match std::fs::rename(src, dst) {
        Ok(_) => Ok(()),
        Err(e) => {
            if let Some(os_error) = e.raw_os_error() {
                if os_error == 18 || os_error == 17 {
                    let dst_parent_path = dst.parent().ok_or_else(|| err!("Invalid path"))?;
                    let temp_dir = tempfile::TempDir::new_in(dst_parent_path)?;
                    copy_dir(src, temp_dir.path())?;

                    std::fs::rename(temp_dir.path(), dst)?;

                    delete_dir(src)?;
                    Ok(())
                } else {
                    Err(e.into())
                }
            } else {
                Err(e.into())
            }
        }
    }
}

pub(crate) async fn async_move_dir(src: &Path, dst: &Path) -> Result<()> {
    let src = src.to_path_buf();
    let dst = dst.to_path_buf();
    tokio::task::spawn_blocking(move || {
        move_dir(&src, &dst)?;
        Ok(())
    })
    .await?
}

pub(crate) fn copy_dir(src: &Path, dst: &Path) -> Result<()> {
    let parent_path = src.parent().ok_or_else(|| err!("Invalid path"))?;
    let temp_dir = tempfile::TempDir::new_in(parent_path)?;

    fs_extra::dir::copy(
        src,
        temp_dir.path(),
        &fs_extra::dir::CopyOptions::new().content_only(true),
    )?;

    if dst.exists() {
        delete_dir(dst)?;
    }

    let temp_path = temp_dir.path();
    std::fs::rename(temp_path, dst)?;

    Ok(())
}

pub(crate) async fn async_copy_dir(src: &Path, dst: &Path) -> Result<()> {
    let src = src.to_path_buf();
    let dst = dst.to_path_buf();
    tokio::task::spawn_blocking(move || {
        copy_dir(&src, &dst)?;
        Ok(())
    })
    .await?
}

pub(crate) fn delete_dir(path: &Path) -> Result<()> {
    if !path.exists() {
        return Ok(());
    }

    let parent_path = path.parent().ok_or_else(|| err!("Invalid path"))?;
    let file_name = path.file_name().ok_or_else(|| err!("Invalid path"))?;

    let temp_dir = tempfile::Builder::new()
        .prefix(".delete_")
        .tempdir_in(parent_path)?;
    let temp_path = temp_dir.path().join(file_name);

    std::fs::rename(path, &temp_path)?;

    std::fs::remove_dir_all(&temp_path)?;

    Ok(())
}

pub(crate) async fn async_delete_dir(path: &Path) -> Result<()> {
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || {
        delete_dir(&path)?;
        Ok(())
    })
    .await?
}

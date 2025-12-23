use std::io::Write as _;

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum AtomicFsError {
    #[error("Invalid path")]
    InvalidPath,
    #[error("File system error")]
    Io(#[source] std::io::Error),
    #[error("File system copy error")]
    FsExtra(#[source] fs_extra::error::Error),
    #[error("Failed to persist temp file for {path}")]
    Persist {
        path: PathBuf,
        #[source]
        source: tempfile::PersistError,
    },
    #[error("Failed to persist temp path for {path}")]
    PersistPath {
        path: PathBuf,
        #[source]
        source: tempfile::PathPersistError,
    },
    #[error("Failed to join blocking task")]
    Join(#[source] tokio::task::JoinError),
}

pub type AtomicFsResult<T> = Result<T, AtomicFsError>;

pub fn write(path: &Path, content: &[u8]) -> AtomicFsResult<()> {
    let parent_path = path.parent().ok_or(AtomicFsError::InvalidPath)?;

    let temp = tempfile::NamedTempFile::new_in(parent_path).map_err(AtomicFsError::Io)?;

    temp.as_file()
        .write_all(content)
        .map_err(AtomicFsError::Io)?;

    temp.as_file().sync_all().map_err(AtomicFsError::Io)?;

    temp.persist(path)
        .map_err(|source| AtomicFsError::Persist {
            path: path.to_path_buf(),
            source,
        })?;

    Ok(())
}

pub async fn async_write(path: &Path, content: &[u8]) -> AtomicFsResult<()> {
    let path = path.to_path_buf();
    let content = content.to_vec();
    tokio::task::spawn_blocking(move || {
        write(&path, &content)?;
        Ok(())
    })
    .await
    .map_err(AtomicFsError::Join)??;

    Ok(())
}

pub fn copy(from: &Path, to: &Path) -> AtomicFsResult<()> {
    let parent_path = to.parent().ok_or(AtomicFsError::InvalidPath)?;

    let temp_file = tempfile::NamedTempFile::new_in(parent_path).map_err(AtomicFsError::Io)?;

    let temp_path = temp_file.into_temp_path();

    std::fs::copy(from, &temp_path).map_err(AtomicFsError::Io)?;

    let file = std::fs::File::open(&temp_path).map_err(AtomicFsError::Io)?;
    file.sync_all().map_err(AtomicFsError::Io)?;

    temp_path
        .persist(to)
        .map_err(|source| AtomicFsError::PersistPath {
            path: to.to_path_buf(),
            source,
        })?;

    Ok(())
}

pub async fn async_copy(src: &Path, dst: &Path) -> AtomicFsResult<()> {
    let src = src.to_path_buf();
    let dst = dst.to_path_buf();
    tokio::task::spawn_blocking(move || {
        copy(&src, &dst)?;
        Ok(())
    })
    .await
    .map_err(AtomicFsError::Join)??;

    Ok(())
}

pub fn move_dir(src: &Path, dst: &Path) -> AtomicFsResult<()> {
    match std::fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(e) => {
            if let Some(os_error) = e.raw_os_error() {
                if os_error == 18 || os_error == 17 {
                    let dst_parent_path = dst.parent().ok_or(AtomicFsError::InvalidPath)?;
                    let temp_dir =
                        tempfile::TempDir::new_in(dst_parent_path).map_err(AtomicFsError::Io)?;
                    copy_dir(src, temp_dir.path())?;

                    std::fs::rename(temp_dir.path(), dst).map_err(AtomicFsError::Io)?;

                    delete_dir(src)?;
                    Ok(())
                } else {
                    Err(AtomicFsError::Io(e))
                }
            } else {
                Err(AtomicFsError::Io(e))
            }
        }
    }
}

pub async fn async_move_dir(src: &Path, dst: &Path) -> AtomicFsResult<()> {
    let src = src.to_path_buf();
    let dst = dst.to_path_buf();
    tokio::task::spawn_blocking(move || {
        move_dir(&src, &dst)?;
        Ok(())
    })
    .await
    .map_err(AtomicFsError::Join)??;

    Ok(())
}

pub fn copy_dir(src: &Path, dst: &Path) -> AtomicFsResult<()> {
    let parent_path = src.parent().ok_or(AtomicFsError::InvalidPath)?;
    let temp_dir = tempfile::TempDir::new_in(parent_path).map_err(AtomicFsError::Io)?;

    fs_extra::dir::copy(
        src,
        temp_dir.path(),
        &fs_extra::dir::CopyOptions::new().content_only(true),
    )
    .map_err(AtomicFsError::FsExtra)?;

    if dst.exists() {
        delete_dir(dst)?;
    }

    let temp_path = temp_dir.path();
    std::fs::rename(temp_path, dst).map_err(AtomicFsError::Io)?;

    Ok(())
}

pub async fn async_copy_dir(src: &Path, dst: &Path) -> AtomicFsResult<()> {
    let src = src.to_path_buf();
    let dst = dst.to_path_buf();
    tokio::task::spawn_blocking(move || {
        copy_dir(&src, &dst)?;
        Ok(())
    })
    .await
    .map_err(AtomicFsError::Join)??;

    Ok(())
}

pub fn delete_dir(path: &Path) -> AtomicFsResult<()> {
    if !path.exists() {
        return Ok(());
    }

    let parent_path = path.parent().ok_or(AtomicFsError::InvalidPath)?;
    let file_name = path.file_name().ok_or(AtomicFsError::InvalidPath)?;

    let temp_dir = tempfile::Builder::new()
        .prefix(".delete_")
        .tempdir_in(parent_path)
        .map_err(AtomicFsError::Io)?;
    let temp_path = temp_dir.path().join(file_name);

    std::fs::rename(path, &temp_path).map_err(AtomicFsError::Io)?;

    std::fs::remove_dir_all(&temp_path).map_err(AtomicFsError::Io)?;

    Ok(())
}

pub async fn async_delete_dir(path: &Path) -> AtomicFsResult<()> {
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || {
        delete_dir(&path)?;
        Ok(())
    })
    .await
    .map_err(AtomicFsError::Join)??;

    Ok(())
}

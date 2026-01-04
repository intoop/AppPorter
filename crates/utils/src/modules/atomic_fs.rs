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

#[derive(Debug)]
pub struct WriteHandle {
    temp: tempfile::NamedTempFile,
    dest: PathBuf,
}

pub fn write_prepare(path: &Path, content: &[u8]) -> AtomicFsResult<WriteHandle> {
    let parent_path = path.parent().ok_or(AtomicFsError::InvalidPath)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent_path).map_err(AtomicFsError::Io)?;

    temp.as_file_mut()
        .write_all(content)
        .map_err(AtomicFsError::Io)?;
    temp.as_file().sync_all().map_err(AtomicFsError::Io)?;

    Ok(WriteHandle {
        temp,
        dest: path.to_path_buf(),
    })
}

pub fn write_commit(handle: WriteHandle) -> AtomicFsResult<()> {
    handle
        .temp
        .persist(&handle.dest)
        .map_err(|source| AtomicFsError::Persist {
            path: handle.dest,
            source,
        })?;
    Ok(())
}

pub fn write(path: &Path, content: &[u8]) -> AtomicFsResult<()> {
    let handle = write_prepare(path, content)?;
    write_commit(handle)
}

pub async fn async_write(path: &Path, content: &[u8]) -> AtomicFsResult<()> {
    let path = path.to_path_buf();
    let content = content.to_vec();
    tokio::task::spawn_blocking(move || write(&path, &content))
        .await
        .map_err(AtomicFsError::Join)?
}

#[derive(Debug)]
pub struct CopyHandle {
    temp_path: tempfile::TempPath,
    dest: PathBuf,
}

pub fn copy_prepare(from: &Path, to: &Path) -> AtomicFsResult<CopyHandle> {
    let parent_path = to.parent().ok_or(AtomicFsError::InvalidPath)?;
    let temp_file = tempfile::NamedTempFile::new_in(parent_path).map_err(AtomicFsError::Io)?;
    let temp_path = temp_file.into_temp_path();

    std::fs::copy(from, &temp_path).map_err(AtomicFsError::Io)?;

    let file = std::fs::File::open(&temp_path).map_err(AtomicFsError::Io)?;
    file.sync_all().map_err(AtomicFsError::Io)?;

    Ok(CopyHandle {
        temp_path,
        dest: to.to_path_buf(),
    })
}

pub fn copy_commit(handle: CopyHandle) -> AtomicFsResult<()> {
    handle
        .temp_path
        .persist(&handle.dest)
        .map_err(|source| AtomicFsError::PersistPath {
            path: handle.dest,
            source,
        })?;
    Ok(())
}

pub fn copy(from: &Path, to: &Path) -> AtomicFsResult<()> {
    let handle = copy_prepare(from, to)?;
    copy_commit(handle)
}

pub async fn async_copy(src: &Path, dst: &Path) -> AtomicFsResult<()> {
    let src = src.to_path_buf();
    let dst = dst.to_path_buf();
    tokio::task::spawn_blocking(move || copy(&src, &dst))
        .await
        .map_err(AtomicFsError::Join)?
}

#[derive(Debug)]
pub enum MoveDirHandle {
    Rename {
        src: PathBuf,
        dst: PathBuf,
    },
    CopyRename {
        temp_dir: tempfile::TempDir,
        src: PathBuf,
        dst: PathBuf,
    },
}

pub fn move_dir_prepare(src: &Path, dst: &Path) -> AtomicFsResult<MoveDirHandle> {
    // 尝试直接重命名（同分区）
    // 注意：这里不能直接 rename，因为 prepare 不能修改目标路径。
    // 我们通过测试 rename 是否可行来决定策略。
    // 但 Windows 下 rename 目标存在会失败，所以这里我们先假设如果同分区就用 Rename 策略。

    // 简单起见，我们检查是否在同一个驱动器
    let src_abs = std::fs::canonicalize(src).unwrap_or_else(|_| src.to_path_buf());
    let dst_parent = dst
        .parent()
        .and_then(|p| std::fs::canonicalize(p).ok())
        .unwrap_or_else(|| dst.to_path_buf());

    if src_abs.ancestors().last() == dst_parent.ancestors().last() {
        Ok(MoveDirHandle::Rename {
            src: src.to_path_buf(),
            dst: dst.to_path_buf(),
        })
    } else {
        let dst_parent_path = dst.parent().ok_or(AtomicFsError::InvalidPath)?;
        let temp_dir = tempfile::TempDir::new_in(dst_parent_path).map_err(AtomicFsError::Io)?;
        copy_dir(src, temp_dir.path())?;
        Ok(MoveDirHandle::CopyRename {
            temp_dir,
            src: src.to_path_buf(),
            dst: dst.to_path_buf(),
        })
    }
}

pub fn move_dir_commit(handle: MoveDirHandle) -> AtomicFsResult<()> {
    match handle {
        MoveDirHandle::Rename { src, dst } => {
            std::fs::rename(src, dst).map_err(AtomicFsError::Io)?;
        }
        MoveDirHandle::CopyRename { temp_dir, src, dst } => {
            std::fs::rename(temp_dir.path(), dst).map_err(AtomicFsError::Io)?;
            delete_dir(&src)?;
        }
    }
    Ok(())
}

pub fn move_dir(src: &Path, dst: &Path) -> AtomicFsResult<()> {
    let handle = move_dir_prepare(src, dst)?;
    move_dir_commit(handle)
}

pub async fn async_move_dir(src: &Path, dst: &Path) -> AtomicFsResult<()> {
    let src = src.to_path_buf();
    let dst = dst.to_path_buf();
    tokio::task::spawn_blocking(move || move_dir(&src, &dst))
        .await
        .map_err(AtomicFsError::Join)?
}
#[derive(Debug)]
pub struct CopyDirHandle {
    temp_dir: tempfile::TempDir,
    dest: PathBuf,
}

pub fn copy_dir_prepare(src: &Path, dst: &Path) -> AtomicFsResult<CopyDirHandle> {
    let parent_path = dst.parent().ok_or(AtomicFsError::InvalidPath)?;
    let temp_dir = tempfile::TempDir::new_in(parent_path).map_err(AtomicFsError::Io)?;

    fs_extra::dir::copy(
        src,
        temp_dir.path(),
        &fs_extra::dir::CopyOptions::new().content_only(true),
    )
    .map_err(AtomicFsError::FsExtra)?;

    Ok(CopyDirHandle {
        temp_dir,
        dest: dst.to_path_buf(),
    })
}

#[allow(clippy::needless_pass_by_value)]
pub fn copy_dir_commit(handle: CopyDirHandle) -> AtomicFsResult<()> {
    if handle.dest.exists() {
        delete_dir(&handle.dest)?;
    }
    std::fs::rename(handle.temp_dir.path(), &handle.dest).map_err(AtomicFsError::Io)?;
    Ok(())
}

pub fn copy_dir(src: &Path, dst: &Path) -> AtomicFsResult<()> {
    let handle = copy_dir_prepare(src, dst)?;
    copy_dir_commit(handle)
}

pub async fn async_copy_dir(src: &Path, dst: &Path) -> AtomicFsResult<()> {
    let src = src.to_path_buf();
    let dst = dst.to_path_buf();
    tokio::task::spawn_blocking(move || copy_dir(&src, &dst))
        .await
        .map_err(AtomicFsError::Join)?
}

#[derive(Debug)]
pub struct DeleteDirHandle {
    pub temp_dir: tempfile::TempDir,
    pub original_path: PathBuf,
}

pub fn delete_dir_prepare(path: &Path) -> AtomicFsResult<Option<DeleteDirHandle>> {
    if !path.exists() {
        return Ok(None);
    }

    let parent_path = path.parent().ok_or(AtomicFsError::InvalidPath)?;
    let file_name = path.file_name().ok_or(AtomicFsError::InvalidPath)?;

    let temp_dir = tempfile::Builder::new()
        .prefix(".delete_")
        .tempdir_in(parent_path)
        .map_err(AtomicFsError::Io)?;

    let temp_path = temp_dir.path().join(file_name);
    std::fs::rename(path, &temp_path).map_err(AtomicFsError::Io)?;

    Ok(Some(DeleteDirHandle {
        temp_dir,
        original_path: path.to_path_buf(),
    }))
}

pub fn delete_dir_rollback(handle: DeleteDirHandle) -> AtomicFsResult<()> {
    let file_name = handle
        .original_path
        .file_name()
        .ok_or(AtomicFsError::InvalidPath)?;
    let temp_path = handle.temp_dir.path().join(file_name);
    std::fs::rename(temp_path, handle.original_path).map_err(AtomicFsError::Io)?;
    Ok(())
}

pub fn delete_dir_commit(handle: Option<DeleteDirHandle>) -> AtomicFsResult<()> {
    if let Some(h) = handle {
        // TempDir drop 时会自动删除，但我们显式删除以确保立即释放空间
        std::fs::remove_dir_all(h.temp_dir.path()).map_err(AtomicFsError::Io)?;
    }
    Ok(())
}

pub fn delete_dir(path: &Path) -> AtomicFsResult<()> {
    let handle = delete_dir_prepare(path)?;
    delete_dir_commit(handle)
}

pub async fn async_delete_dir(path: &Path) -> AtomicFsResult<()> {
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || delete_dir(&path))
        .await
        .map_err(AtomicFsError::Join)?
}

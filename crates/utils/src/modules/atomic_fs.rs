use std::io::Write as _;

use crate::prelude::*;

#[derive(Debug)]
pub struct WriteHandle {
    temp: tempfile::NamedTempFile,
    dest: PathBuf,
}

pub fn write_prepare(path: &Path, content: &[u8]) -> Result<WriteHandle> {
    let parent_path = path.parent().context("Invalid path")?;
    let mut temp = tempfile::NamedTempFile::new_in(parent_path).context("File system error")?;

    temp.as_file_mut()
        .write_all(content)
        .context("File system error")?;
    temp.as_file().sync_all().context("File system error")?;

    Ok(WriteHandle {
        temp,
        dest: path.to_path_buf(),
    })
}

pub fn write_commit(handle: WriteHandle) -> Result<()> {
    handle
        .temp
        .persist(&handle.dest)
        .with_context(|| format!("Failed to persist temp file for {}", handle.dest.display()))?;
    Ok(())
}

pub fn write(path: &Path, content: &[u8]) -> Result<()> {
    let handle = write_prepare(path, content)?;
    write_commit(handle)
}

pub async fn async_write(path: &Path, content: &[u8]) -> Result<()> {
    let path = path.to_path_buf();
    let content = content.to_vec();
    tokio::task::spawn_blocking(move || write(&path, &content))
        .await
        .context("Failed to join blocking task")?
}

#[derive(Debug)]
pub struct CopyHandle {
    temp_path: tempfile::TempPath,
    dest: PathBuf,
}

pub fn copy_prepare(from: &Path, to: &Path) -> Result<CopyHandle> {
    let parent_path = to.parent().context("Invalid path")?;
    std::fs::create_dir_all(parent_path)
        .with_context(|| format!("Failed to create directory {}", parent_path.display()))?;
    let mut temp_file = tempfile::NamedTempFile::new_in(parent_path)
        .with_context(|| format!("Failed to create temp file in {}", parent_path.display()))?;

    std::io::copy(&mut std::fs::File::open(from)?, temp_file.as_file_mut())
        .with_context(|| format!("Failed to copy from {} to temp", from.display()))?;

    temp_file
        .as_file()
        .sync_all()
        .with_context(|| format!("Failed to sync temp file"))?;

    let temp_path = temp_file.into_temp_path();

    Ok(CopyHandle {
        temp_path,
        dest: to.to_path_buf(),
    })
}

pub fn copy_commit(handle: CopyHandle) -> Result<()> {
    handle
        .temp_path
        .persist(&handle.dest)
        .with_context(|| format!("Failed to persist temp path for {}", handle.dest.display()))?;
    Ok(())
}

pub fn copy(from: &Path, to: &Path) -> Result<()> {
    let handle = copy_prepare(from, to)?;
    copy_commit(handle)
}

pub async fn async_copy(src: &Path, dst: &Path) -> Result<()> {
    let src = src.to_path_buf();
    let dst = dst.to_path_buf();
    tokio::task::spawn_blocking(move || copy(&src, &dst))
        .await
        .context("Failed to join blocking task")?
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

pub fn move_dir_prepare(src: &Path, dst: &Path) -> Result<MoveDirHandle> {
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
        let dst_parent_path = dst.parent().context("Invalid path")?;
        let temp_dir = tempfile::TempDir::new_in(dst_parent_path).context("File system error")?;
        copy_dir(src, temp_dir.path())?;
        Ok(MoveDirHandle::CopyRename {
            temp_dir,
            src: src.to_path_buf(),
            dst: dst.to_path_buf(),
        })
    }
}

pub fn move_dir_commit(handle: MoveDirHandle) -> Result<()> {
    match handle {
        MoveDirHandle::Rename { src, dst } => {
            std::fs::rename(src, dst).context("File system error")?;
        }
        MoveDirHandle::CopyRename { temp_dir, src, dst } => {
            std::fs::rename(temp_dir.path(), dst).context("File system error")?;
            delete_dir(&src)?;
        }
    }
    Ok(())
}

pub fn move_dir(src: &Path, dst: &Path) -> Result<()> {
    let handle = move_dir_prepare(src, dst)?;
    move_dir_commit(handle)
}

pub async fn async_move_dir(src: &Path, dst: &Path) -> Result<()> {
    let src = src.to_path_buf();
    let dst = dst.to_path_buf();
    tokio::task::spawn_blocking(move || move_dir(&src, &dst))
        .await
        .context("Failed to join blocking task")?
}
#[derive(Debug)]
pub struct CopyDirHandle {
    temp_dir: tempfile::TempDir,
    dest: PathBuf,
}

pub fn copy_dir_prepare(src: &Path, dst: &Path) -> Result<CopyDirHandle> {
    let parent_path = dst.parent().context("Invalid path")?;
    let temp_dir = tempfile::TempDir::new_in(parent_path).context("File system error")?;

    fs_extra::dir::copy(
        src,
        temp_dir.path(),
        &fs_extra::dir::CopyOptions::new().content_only(true),
    )
    .context("File system copy error")?;

    Ok(CopyDirHandle {
        temp_dir,
        dest: dst.to_path_buf(),
    })
}

pub fn copy_dir_commit(handle: CopyDirHandle) -> Result<()> {
    if handle.dest.exists() {
        delete_dir(&handle.dest)?;
    }
    std::fs::rename(handle.temp_dir.path(), &handle.dest).context("File system error")?;
    Ok(())
}

pub fn copy_dir(src: &Path, dst: &Path) -> Result<()> {
    let handle = copy_dir_prepare(src, dst)?;
    copy_dir_commit(handle)
}

pub async fn async_copy_dir(src: &Path, dst: &Path) -> Result<()> {
    let src = src.to_path_buf();
    let dst = dst.to_path_buf();
    tokio::task::spawn_blocking(move || copy_dir(&src, &dst))
        .await
        .context("Failed to join blocking task")?
}

#[derive(Debug)]
pub struct DeleteDirHandle {
    pub temp_dir: tempfile::TempDir,
    pub original_path: PathBuf,
}

pub fn delete_dir_prepare(path: &Path) -> Result<Option<DeleteDirHandle>> {
    if !path.exists() {
        return Ok(None);
    }

    let parent_path = path.parent().context("Invalid path")?;
    let file_name = path.file_name().context("Invalid path")?;

    let temp_dir = tempfile::Builder::new()
        .prefix(".delete_")
        .tempdir_in(parent_path)
        .context("File system error")?;

    let temp_path = temp_dir.path().join(file_name);
    std::fs::rename(path, &temp_path).context("File system error")?;

    Ok(Some(DeleteDirHandle {
        temp_dir,
        original_path: path.to_path_buf(),
    }))
}

pub fn delete_dir_rollback(handle: DeleteDirHandle) -> Result<()> {
    let file_name = handle.original_path.file_name().context("Invalid path")?;
    let temp_path = handle.temp_dir.path().join(file_name);
    std::fs::rename(temp_path, handle.original_path).context("File system error")?;
    Ok(())
}

pub fn delete_dir_commit(handle: Option<DeleteDirHandle>) -> Result<()> {
    if let Some(h) = handle {
        // TempDir drop 时会自动删除，但我们显式删除以确保立即释放空间
        std::fs::remove_dir_all(h.temp_dir.path()).context("File system error")?;
    }
    Ok(())
}

pub fn delete_dir(path: &Path) -> Result<()> {
    let handle = delete_dir_prepare(path)?;
    delete_dir_commit(handle)
}

pub async fn async_delete_dir(path: &Path) -> Result<()> {
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || delete_dir(&path))
        .await
        .context("Failed to join blocking task")?
}

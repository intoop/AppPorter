use futures_util::future::BoxFuture;

use crate::prelude::*;

#[derive(Debug)]
pub enum MoveHandle {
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

#[tracing::instrument(skip(tx), err)]
pub async fn r#move(src: &Path, dst: &Path, tx: &OptionalSender<f64>) -> Result<MoveHandle> {
    let src_abs = std::fs::canonicalize(src).unwrap_or_else(|_| src.to_path_buf());
    let dst_parent = dst
        .parent()
        .and_then(|p| std::fs::canonicalize(p).ok())
        .unwrap_or_else(|| dst.to_path_buf());

    if src_abs.ancestors().last() == dst_parent.ancestors().last() {
        Ok(MoveHandle::Rename {
            src: src.to_path_buf(),
            dst: dst.to_path_buf(),
        })
    } else {
        let dst_parent_path = dst.parent().ok_or(UtilsError::ParentDirectoryUnavailable)?;
        std::fs::create_dir_all(dst_parent_path)?;
        let temp_dir = tempfile::TempDir::new_in(dst_parent_path)?;
        let src_c = src.to_path_buf();
        let temp_path = temp_dir.path().to_path_buf();
        let tx_clone = tx.clone();
        tokio::task::spawn_blocking(move || {
            fs_extra::dir::copy_with_progress(
                &src_c,
                &temp_path,
                &fs_extra::dir::CopyOptions::new().content_only(true),
                |info| {
                    let pct = if info.total_bytes > 0 {
                        let ratio = u16::try_from(
                            (u128::from(info.copied_bytes.min(info.total_bytes)) * 1000)
                                / u128::from(info.total_bytes),
                        )
                        .unwrap_or(1000);
                        f64::from(ratio) / 10.0
                    } else {
                        100.0_f64
                    };

                    tx_clone.send(pct);

                    fs_extra::dir::TransitProcessResult::ContinueOrAbort
                },
            )
        })
        .await??;
        Ok(MoveHandle::CopyRename {
            temp_dir,
            src: src.to_path_buf(),
            dst: dst.to_path_buf(),
        })
    }
}
impl MoveHandle {
    #[tracing::instrument(skip(self), err)]
    pub fn commit(self) -> Result<()> {
        match self {
            MoveHandle::Rename { src, dst } => {
                std::fs::rename(src, dst)?;
            }
            MoveHandle::CopyRename { temp_dir, src, dst } => {
                std::fs::rename(temp_dir.path(), dst)?;
                delete(&src)?;
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct CopyHandle {
    temp_dir: tempfile::TempDir,
    dest: PathBuf,
}

#[tracing::instrument(skip(tx), err)]
pub async fn copy(src: &Path, dst: &Path, tx: &OptionalSender<f64>) -> Result<CopyHandle> {
    let parent_path = dst.parent().ok_or(UtilsError::ParentDirectoryUnavailable)?;
    tokio::fs::create_dir_all(parent_path).await?;
    let temp_dir = tempfile::TempDir::new_in(parent_path)?;
    let src_c = src.to_path_buf();
    let temp_path = temp_dir.path().to_path_buf();
    let tx_clone = tx.clone();
    tokio::task::spawn_blocking(move || {
        fs_extra::dir::copy_with_progress(
            &src_c,
            &temp_path,
            &fs_extra::dir::CopyOptions::new().content_only(true),
            |info| {
                let pct = if info.total_bytes > 0 {
                    let ratio = u16::try_from(
                        (u128::from(info.copied_bytes.min(info.total_bytes)) * 1000)
                            / u128::from(info.total_bytes),
                    )
                    .unwrap_or(1000);
                    f64::from(ratio) / 10.0
                } else {
                    100.0_f64
                };
                tx_clone.send(pct);
                fs_extra::dir::TransitProcessResult::ContinueOrAbort
            },
        )
    })
    .await??;

    Ok(CopyHandle {
        temp_dir,
        dest: dst.to_path_buf(),
    })
}

impl CopyHandle {
    #[tracing::instrument(skip(self), err)]
    pub fn commit(self) -> Result<()> {
        if self.dest.exists() {
            delete(&self.dest)?;
        }
        std::fs::rename(self.temp_dir.path(), &self.dest)?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct DeleteHandle {
    pub temp_dir: tempfile::TempDir,
    pub original_path: PathBuf,
}

#[tracing::instrument(err)]
pub fn delete(path: &Path) -> Result<Option<DeleteHandle>> {
    if !path.exists() {
        return Ok(None);
    }

    let parent_path = path
        .parent()
        .ok_or(UtilsError::ParentDirectoryUnavailable)?;
    let file_name = path.file_name().ok_or(UtilsError::FileNameUnavailable)?;

    let temp_dir = tempfile::Builder::new()
        .prefix(".delete_")
        .tempdir_in(parent_path)?;

    let temp_path = temp_dir.path().join(file_name);
    std::fs::rename(path, &temp_path)?;

    Ok(Some(DeleteHandle {
        temp_dir,
        original_path: path.to_path_buf(),
    }))
}

impl DeleteHandle {
    #[tracing::instrument(skip(self), err)]
    pub fn rollback(self) -> Result<()> {
        let file_name = self
            .original_path
            .file_name()
            .ok_or(UtilsError::FileNameUnavailable)?;
        let temp_path = self.temp_dir.path().join(file_name);
        std::fs::rename(temp_path, self.original_path)?;
        Ok(())
    }

    #[tracing::instrument(skip(self), err)]
    pub fn commit(self) -> Result<()> {
        std::fs::remove_dir_all(self.temp_dir.path())?;
        Ok(())
    }
}

#[tracing::instrument(err)]
pub fn clean(path: &Path) -> Result<()> {
    if path.exists() {
        delete(path)?;
    }

    std::fs::create_dir_all(path)?;

    Ok(())
}

#[tracing::instrument(skip(original_exe_path), err)]
pub async fn flatten(
    contents_path: &Path,
    original_exe_path: Option<PathBuf>,
) -> Result<Option<PathBuf>> {
    for iteration in 0..3 {
        let mut entries = tokio::fs::read_dir(contents_path).await?;
        let mut items = Vec::new();

        while let Some(entry) = entries.next_entry().await? {
            items.push(entry.file_name().to_string_lossy().to_string());
        }

        if items.len() == 1 {
            let single_item = &items[0];
            let single_item_path = contents_path.join(single_item);

            if tokio::fs::metadata(&single_item_path).await?.is_dir() {
                let temp_dir = contents_path.join(format!("__temp_flatten_{iteration}__"));

                for attempt in 0..5 {
                    match tokio::fs::rename(&single_item_path, &temp_dir).await {
                        Ok(()) => break,
                        Err(_) if attempt < 4 => {
                            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                        }
                        Err(e) => {
                            return Err(UtilsError::RenameFailed {
                                source_path: single_item_path,
                                target_path: temp_dir,
                                source: e,
                            }
                            .into());
                        }
                    }
                }

                let mut temp_entries = tokio::fs::read_dir(&temp_dir).await?;
                while let Some(entry) = temp_entries.next_entry().await? {
                    let source = entry.path();
                    let target = contents_path.join(entry.file_name());

                    for attempt in 0..5 {
                        match tokio::fs::rename(&source, &target).await {
                            Ok(()) => break,
                            Err(_) if attempt < 4 => {
                                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                            }
                            Err(e) => {
                                return Err(UtilsError::RenameFailed {
                                    source_path: source,
                                    target_path: target,
                                    source: e,
                                }
                                .into());
                            }
                        }
                    }
                }

                tokio::fs::remove_dir(&temp_dir).await?;
            } else {
                break;
            }
        } else {
            break;
        }
    }

    if let Some(exe_path) = original_exe_path {
        let potential_path = contents_path.join(&exe_path);

        if potential_path.exists() && potential_path.is_file() {
            return Ok(Some(exe_path));
        }

        let exe_name = exe_path
            .file_name()
            .ok_or(UtilsError::FileNameUnavailable)?
            .to_string_lossy()
            .to_string();

        let actual_exe_path = find_executable(contents_path, &exe_name)
            .await?
            .ok_or_else(|| UtilsError::ExecutableNotFound {
                name: exe_name,
                path: contents_path.to_path_buf(),
            })?;

        let relative_path = actual_exe_path
            .strip_prefix(contents_path)
            .map(Path::to_path_buf)?;

        Ok(Some(relative_path))
    } else {
        Ok(None)
    }
}

#[must_use]
pub fn find_executable<'a>(
    dir_path: &'a Path,
    exe_name: &'a str,
) -> BoxFuture<'a, Result<Option<PathBuf>>> {
    Box::pin(async move {
        let mut entries = tokio::fs::read_dir(dir_path).await?;

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            let file_name = entry.file_name().to_string_lossy().to_string();

            if path.is_file() && file_name.eq_ignore_ascii_case(exe_name) {
                return Ok(Some(path));
            } else if path.is_dir()
                && let Ok(Some(found_path)) = find_executable(&path, exe_name).await
            {
                return Ok(Some(found_path));
            }
        }

        Ok(None)
    })
}

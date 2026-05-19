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
        let dst_parent_path = dst.parent().context("Invalid path")?;
        std::fs::create_dir_all(dst_parent_path)
            .with_context(|| format!("Failed to create directory {}", dst_parent_path.display()))?;
        let temp_dir = tempfile::TempDir::new_in(dst_parent_path).context("File system error")?;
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
                    if let Some(sender) = &tx_clone.0 {
                        let _ = sender.blocking_send(pct);
                    }
                    fs_extra::dir::TransitProcessResult::ContinueOrAbort
                },
            )
        })
        .await?
        .context("File system copy error")?;
        Ok(MoveHandle::CopyRename {
            temp_dir,
            src: src.to_path_buf(),
            dst: dst.to_path_buf(),
        })
    }
}
impl MoveHandle {
    pub fn commit(self) -> Result<()> {
        match self {
            MoveHandle::Rename { src, dst } => {
                std::fs::rename(src, dst).context("File system error")?;
            }
            MoveHandle::CopyRename { temp_dir, src, dst } => {
                std::fs::rename(temp_dir.path(), dst).context("File system error")?;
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

pub async fn copy(src: &Path, dst: &Path, tx: &OptionalSender<f64>) -> Result<CopyHandle> {
    let parent_path = dst.parent().context("Invalid path")?;
    tokio::fs::create_dir_all(parent_path)
        .await
        .with_context(|| format!("Failed to create directory {}", parent_path.display()))?;
    let temp_dir = tempfile::TempDir::new_in(parent_path).context("File system error")?;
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
                if let Some(sender) = &tx_clone.0 {
                    let _ = sender.blocking_send(pct);
                }
                fs_extra::dir::TransitProcessResult::ContinueOrAbort
            },
        )
    })
    .await?
    .context("File system copy error")?;

    Ok(CopyHandle {
        temp_dir,
        dest: dst.to_path_buf(),
    })
}

impl CopyHandle {
    pub fn commit(self) -> Result<()> {
        if self.dest.exists() {
            delete(&self.dest)?;
        }
        std::fs::rename(self.temp_dir.path(), &self.dest).context("File system error")?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct DeleteHandle {
    pub temp_dir: tempfile::TempDir,
    pub original_path: PathBuf,
}

pub fn delete(path: &Path) -> Result<Option<DeleteHandle>> {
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

    Ok(Some(DeleteHandle {
        temp_dir,
        original_path: path.to_path_buf(),
    }))
}

impl DeleteHandle {
    pub fn rollback(self) -> Result<()> {
        let file_name = self.original_path.file_name().context("Invalid path")?;
        let temp_path = self.temp_dir.path().join(file_name);
        std::fs::rename(temp_path, self.original_path).context("File system error")?;
        Ok(())
    }

    pub fn commit(self) -> Result<()> {
        std::fs::remove_dir_all(self.temp_dir.path()).context("File system error")?;
        Ok(())
    }
}

pub fn clean(path: &Path) -> Result<()> {
    if path.exists() {
        delete(path)?;
    }

    std::fs::create_dir_all(path)
        .with_context(|| format!("Failed to create directory {}", path.display()))?;

    Ok(())
}

pub async fn flatten(
    contents_path: &Path,
    original_exe_path: Option<PathBuf>,
) -> Result<Option<PathBuf>> {
    for iteration in 0..3 {
        let mut entries = tokio::fs::read_dir(contents_path)
            .await
            .with_context(|| format!("Failed to read directory {}", contents_path.display()))?;
        let mut items = Vec::new();

        while let Some(entry) = entries.next_entry().await.with_context(|| {
            format!(
                "Failed to read directory entry in {}",
                contents_path.display()
            )
        })? {
            items.push(entry.file_name().to_string_lossy().to_string());
        }

        if items.len() == 1 {
            let single_item = &items[0];
            let single_item_path = contents_path.join(single_item);

            if tokio::fs::metadata(&single_item_path)
                .await
                .with_context(|| {
                    format!("Failed to read metadata for {}", single_item_path.display())
                })?
                .is_dir()
            {
                let temp_dir = contents_path.join(format!("__temp_flatten_{iteration}__"));

                for attempt in 0..5 {
                    match tokio::fs::rename(&single_item_path, &temp_dir).await {
                        Ok(()) => break,
                        Err(_) if attempt < 4 => {
                            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                        }
                        Err(e) => {
                            anyhow::bail!(
                                "Failed to rename {} to {}: {}",
                                single_item_path.display(),
                                temp_dir.display(),
                                e
                            );
                        }
                    }
                }

                let mut temp_entries = tokio::fs::read_dir(&temp_dir)
                    .await
                    .with_context(|| format!("Failed to read directory {}", temp_dir.display()))?;
                while let Some(entry) = temp_entries.next_entry().await.with_context(|| {
                    format!("Failed to read directory entry in {}", temp_dir.display())
                })? {
                    let source = entry.path();
                    let target = contents_path.join(entry.file_name());

                    for attempt in 0..5 {
                        match tokio::fs::rename(&source, &target).await {
                            Ok(()) => break,
                            Err(_) if attempt < 4 => {
                                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                            }
                            Err(e) => {
                                anyhow::bail!(
                                    "Failed to rename {} to {}: {}",
                                    source.display(),
                                    target.display(),
                                    e
                                );
                            }
                        }
                    }
                }

                tokio::fs::remove_dir(&temp_dir).await.with_context(|| {
                    format!("Failed to remove directory {}", temp_dir.display())
                })?;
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
            .context("Failed to find executable file name")?
            .to_string_lossy()
            .to_string();

        let actual_exe_path = find_executable(contents_path, &exe_name)
            .await?
            .with_context(|| {
                format!(
                    "Executable {} not found under {}",
                    exe_name,
                    contents_path.display()
                )
            })?;

        let relative_path = actual_exe_path
            .strip_prefix(contents_path)
            .map(Path::to_path_buf)
            .with_context(|| {
                format!(
                    "Failed to compute relative path for {}",
                    actual_exe_path.display()
                )
            })?;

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
        let mut entries = tokio::fs::read_dir(dir_path)
            .await
            .with_context(|| format!("Failed to read directory {}", dir_path.display()))?;

        while let Some(entry) = entries
            .next_entry()
            .await
            .with_context(|| format!("Failed to read directory entry in {}", dir_path.display()))?
        {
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

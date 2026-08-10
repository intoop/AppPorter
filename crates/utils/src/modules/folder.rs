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
pub async fn r#move(
    src: &Path,
    dst: &Path,
    tx: &optional_watch::Sender<f64>,
) -> Result<MoveHandle> {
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
        let dst_parent_path = dst.parent().ok_code(Error::ParentDirectoryUnavailable)?;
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
            Self::Rename { src, dst } => {
                std::fs::rename(src, dst)?;
            }
            Self::CopyRename { temp_dir, src, dst } => {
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
pub async fn copy(src: &Path, dst: &Path, tx: &optional_watch::Sender<f64>) -> Result<CopyHandle> {
    let parent_path = dst.parent().ok_code(Error::ParentDirectoryUnavailable)?;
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

    let parent_path = path.parent().ok_code(Error::ParentDirectoryUnavailable)?;
    let file_name = path.file_name().ok_code(Error::FileNameUnavailable)?;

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
            .ok_code(Error::FileNameUnavailable)?;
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

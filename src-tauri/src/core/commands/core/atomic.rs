use super::{
    super::{
        utils,
        utils::{fsync_file, rename_and_sync},
    },
    integrity::compute_file_checksum,
};
use crate::prelude::*;

pub(crate) struct AtomicOperation {
    temp_dir: PathBuf,
    committed: bool,
}

impl AtomicOperation {
    pub(crate) async fn new(base_path: &Path) -> Result<Self> {
        let temp_dir = base_path.join(format!("__atomic_{}__", uuid::Uuid::new_v4()));
        fs::create_dir_all(&temp_dir).await?;

        Ok(Self {
            temp_dir,
            committed: false,
        })
    }

    pub(crate) fn temp_dir(&self) -> &Path {
        &self.temp_dir
    }

    pub(crate) async fn commit(mut self) -> Result<()> {
        self.committed = true;
        Ok(())
    }

    #[allow(dead_code)]
    pub(crate) async fn rollback(self) -> Result<()> {
        if self.temp_dir.exists() {
            fs::remove_dir_all(&self.temp_dir).await?;
        }
        Ok(())
    }
}

impl Drop for AtomicOperation {
    fn drop(&mut self) {
        if !self.committed && self.temp_dir.exists() {
            let temp_dir = self.temp_dir.clone();
            std::thread::spawn(move || {
                let rt = tokio::runtime::Runtime::new().unwrap();
                let _ = rt.block_on(async { fs::remove_dir_all(&temp_dir).await });
            });
        }
    }
}

pub(crate) async fn atomic_move_dir(src: PathBuf, dst: PathBuf) -> Result<()> {
    if src == dst {
        return Ok(());
    }

    if !src.exists() {
        return Err(err!("Source path '{}' does not exist", src.display()));
    }

    let parent = dst
        .parent()
        .ok_or_else(|| err!("Invalid destination path"))?;

    let atomic_op = AtomicOperation::new(parent).await?;
    let temp_dst = atomic_op.temp_dir().join(
        dst.file_name()
            .ok_or_else(|| err!("Invalid destination filename"))?,
    );

    let src_clone = src.clone();
    let temp_dst_clone = temp_dst.clone();
    copy_dir_recursive_verified(src.clone(), temp_dst.clone())
        .await
        .map_err(|e| {
            err!(
                "Failed to copy from {} to {}: {}",
                src_clone.display(),
                temp_dst_clone.display(),
                e
            )
        })?;

    if dst.exists() {
        let backup_name = format!("__backup_{}__", uuid::Uuid::new_v4());
        let backup_path = parent.join(&backup_name);

        match fs::rename(&dst, &backup_path).await {
            Ok(_) => {
                let _ = utils::fsync_dir(parent).await;

                match rename_and_sync(&temp_dst, &dst).await {
                    Ok(_) => {
                        let src_clone = src.clone();
                        let backup_clone = backup_path.clone();
                        let cleanup_handle = tokio::spawn(async move {
                            let _ = fs::remove_dir_all(&src_clone).await;
                            let _ = fs::remove_dir_all(&backup_clone).await;
                        });
                        let _ = cleanup_handle.await;
                        atomic_op.commit().await?;
                        Ok(())
                    }
                    Err(e) => {
                        let _ = fs::rename(&backup_path, &dst).await;
                        Err(e)
                    }
                }
            }
            Err(e) => Err(e.into()),
        }
    } else {
        rename_and_sync(&temp_dst, &dst).await?;
        let src_clone = src.clone();
        let cleanup_handle = tokio::spawn(async move {
            let _ = fs::remove_dir_all(&src_clone).await;
        });
        let _ = cleanup_handle.await;
        atomic_op.commit().await?;
        Ok(())
    }
}

pub(crate) async fn atomic_copy_dir(src: PathBuf, dst: PathBuf) -> Result<()> {
    if src == dst {
        return Ok(());
    }

    let parent = dst
        .parent()
        .ok_or_else(|| err!("Invalid destination path"))?;

    let atomic_op = AtomicOperation::new(parent).await?;
    let temp_dst = atomic_op.temp_dir().join(
        dst.file_name()
            .ok_or_else(|| err!("Invalid destination path"))?,
    );

    copy_dir_recursive_verified(src, temp_dst.clone()).await?;

    if dst.exists() {
        let backup_name = format!("__backup_{}__", uuid::Uuid::new_v4());
        let backup_path = parent.join(&backup_name);

        match fs::rename(&dst, &backup_path).await {
            Ok(_) => {
                let _ = utils::fsync_dir(parent).await;

                match rename_and_sync(&temp_dst, &dst).await {
                    Ok(_) => {
                        let _ = fs::remove_dir_all(&backup_path).await;
                        atomic_op.commit().await?;
                    }
                    Err(e) => {
                        let _ = fs::rename(&backup_path, &dst).await;
                        return Err(e);
                    }
                }
            }
            Err(e) => return Err(e.into()),
        }
    } else {
        rename_and_sync(&temp_dst, &dst).await?;
        atomic_op.commit().await?;
    }

    Ok(())
}

#[derive(Serialize, Deserialize)]
struct CopyProgress {
    files_copied: Vec<String>,
    total_files: usize,
    timestamp: u64,
}

async fn copy_dir_recursive_verified(src: PathBuf, dst: PathBuf) -> Result<()> {
    let progress_file = dst.parent().unwrap_or(Path::new(".")).join(format!(
        ".copy_progress_{}",
        dst.file_name().unwrap_or_default().to_string_lossy()
    ));

    let mut progress = if progress_file.exists() {
        if let Ok(content) = fs::read_to_string(&progress_file).await {
            if let Ok(p) = serde_json::from_str::<CopyProgress>(&content) {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                if now - p.timestamp < 3600 {
                    p
                } else {
                    CopyProgress {
                        files_copied: Vec::new(),
                        total_files: 0,
                        timestamp: now,
                    }
                }
            } else {
                CopyProgress {
                    files_copied: Vec::new(),
                    total_files: 0,
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                }
            }
        } else {
            CopyProgress {
                files_copied: Vec::new(),
                total_files: 0,
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            }
        }
    } else {
        CopyProgress {
            files_copied: Vec::new(),
            total_files: 0,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    };

    fs::create_dir_all(&dst).await?;

    let result = copy_dir_recursive_with_progress(&src, &dst, &mut progress, &progress_file).await;

    if result.is_ok() {
        let _ = fs::remove_file(&progress_file).await;
    }

    result
}

async fn copy_dir_recursive_with_progress(
    src: &Path,
    dst: &Path,
    progress: &mut CopyProgress,
    progress_file: &Path,
) -> Result<()> {
    let mut entries = fs::read_dir(src).await?;

    while let Some(entry) = entries.next_entry().await? {
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        let relative_path = src_path
            .strip_prefix(src.parent().unwrap_or(src))
            .unwrap_or(&src_path)
            .to_string_lossy()
            .to_string();

        if progress.files_copied.contains(&relative_path) {
            continue;
        }

        if src_path.is_dir() {
            fs::create_dir_all(&dst_path).await?;
            Box::pin(copy_dir_recursive_with_progress(
                &src_path,
                &dst_path,
                progress,
                progress_file,
            ))
            .await?;
        } else {
            if let Some(parent) = dst_path.parent() {
                fs::create_dir_all(parent).await?;
            }
            copy_file_verified(&src_path, &dst_path).await?;
            progress.files_copied.push(relative_path);

            if progress.files_copied.len().is_multiple_of(10) {
                progress.timestamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                let progress_json = serde_json::to_string(progress)?;
                let _ = fs::write(progress_file, progress_json).await;
            }
        }
    }

    Ok(())
}

async fn copy_file_verified(src: &Path, dst: &Path) -> Result<()> {
    let src_checksum = compute_file_checksum(src).await?;

    fs::copy(src, dst).await?;
    fsync_file(dst).await?;

    let dst_checksum = compute_file_checksum(dst).await?;

    if src_checksum != dst_checksum {
        let _ = fs::remove_file(dst).await;
        return Err(err!("File copy verification failed: checksum mismatch"));
    }

    Ok(())
}

pub(crate) async fn safe_remove_dir(path: &Path) -> Result<()> {
    if !path.exists() {
        return Ok(());
    }

    let parent = path.parent().ok_or_else(|| err!("Invalid path"))?;

    let temp_name = format!("__removing_{}__", uuid::Uuid::new_v4());
    let temp_path = parent.join(&temp_name);

    fs::rename(path, &temp_path).await?;
    let _ = utils::fsync_dir(parent).await;

    let temp_path_clone = temp_path.clone();
    let cleanup_handle = tokio::spawn(async move {
        let _ = fs::remove_dir_all(&temp_path_clone).await;
    });
    let _ = cleanup_handle.await;

    Ok(())
}

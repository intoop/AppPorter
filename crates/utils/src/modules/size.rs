use sysinfo::Disks;

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum SizeError {
    #[error("Failed to read directory {path}")]
    ReadDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to read directory entry in {path}")]
    ReadDirEntry {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to read metadata for {path}")]
    Metadata {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

pub type SizeResult<T> = Result<T, SizeError>;

pub fn check_disk(path: &Path, required_bytes: u64) -> SizeResult<bool> {
    let disks = Disks::new_with_refreshed_list();

    let disk = disks.iter().find(|d| path.starts_with(d.mount_point()));

    if let Some(disk) = disk {
        let available = disk.available_space();
        Ok(available >= required_bytes)
    } else {
        Ok(true)
    }
}

pub async fn estimate_directory(path: &Path) -> SizeResult<u64> {
    if !path.exists() {
        return Ok(0);
    }

    let mut total_size = 0u64;
    let mut stack = vec![path.to_path_buf()];

    while let Some(current_path) = stack.pop() {
        if current_path.is_dir() {
            let mut entries =
                tokio::fs::read_dir(&current_path)
                    .await
                    .map_err(|source| SizeError::ReadDir {
                        path: current_path.clone(),
                        source,
                    })?;
            while let Some(entry) =
                entries
                    .next_entry()
                    .await
                    .map_err(|source| SizeError::ReadDirEntry {
                        path: current_path.clone(),
                        source,
                    })?
            {
                let entry_path = entry.path();
                if entry_path.is_dir() {
                    stack.push(entry_path);
                } else {
                    let metadata = tokio::fs::metadata(&entry_path).await.map_err(|source| {
                        SizeError::Metadata {
                            path: entry_path.clone(),
                            source,
                        }
                    })?;
                    total_size += metadata.len();
                }
            }
        } else {
            let metadata =
                tokio::fs::metadata(&current_path)
                    .await
                    .map_err(|source| SizeError::Metadata {
                        path: current_path.clone(),
                        source,
                    })?;
            total_size += metadata.len();
        }
    }

    Ok(total_size)
}

pub async fn estimate_requiring(contents_path: &Path, backup_needed: bool) -> SizeResult<u64> {
    let contents_size = estimate_directory(contents_path).await?;

    let mut required = contents_size;

    if backup_needed {
        required += contents_size;
    }

    required += contents_size / 2;

    Ok(required)
}

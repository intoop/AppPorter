use std::collections::HashMap;

use app_porter_utils::atomic_fs;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::prelude::*;

#[derive(Debug, Error)]
pub(crate) enum IntegrityError {
    #[error("Failed to compute file checksum for {path}")]
    ComputeChecksum {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to read directory {path}")]
    ReadDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to get metadata for {path}")]
    Metadata {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to serialize backup manifest")]
    Serialize(#[source] serde_json::Error),
    #[error("Failed to save backup manifest to {path}")]
    Save {
        path: PathBuf,
        #[source]
        source: atomic_fs::AtomicFsError,
    },
    #[error("Backup manifest does not exist at {path}")]
    ManifestNotFound { path: PathBuf },
    #[error("Failed to read manifest from {path}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to parse manifest")]
    Parse(#[source] serde_json::Error),
}

pub(crate) type IntegrityResult<T> = Result<T, IntegrityError>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BackupManifest {
    pub(crate) backup_id: String,
    pub(crate) timestamp: String,
    pub(crate) app_id: String,
    pub(crate) manifest_checksum: Option<String>,
    pub(crate) files: HashMap<String, FileChecksum>,
    pub(crate) verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct FileChecksum {
    pub(crate) path: PathBuf,
    pub(crate) checksum: String,
    pub(crate) size: u64,
}

impl BackupManifest {
    #[must_use]
    pub(crate) fn new(app_id: String) -> Self {
        Self {
            backup_id: uuid::Uuid::new_v4().to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            app_id,
            manifest_checksum: None,
            files: HashMap::new(),
            verified: false,
        }
    }

    pub(crate) async fn add_manifest(&mut self, manifest_path: &Path) -> IntegrityResult<()> {
        if manifest_path.exists() {
            let checksum = compute_file_checksum(manifest_path).await?;
            self.manifest_checksum = Some(checksum);
        }
        Ok(())
    }

    pub(crate) async fn add_directory(
        &mut self,
        dir_path: &Path,
        base_path: &Path,
    ) -> IntegrityResult<()> {
        if !dir_path.exists() {
            return Ok(());
        }

        self.scan_directory(dir_path, base_path).await?;
        Ok(())
    }

    async fn scan_directory(&mut self, dir: &Path, base_path: &Path) -> IntegrityResult<()> {
        let mut entries = tokio::fs::read_dir(dir)
            .await
            .map_err(|e| IntegrityError::ReadDir {
                path: dir.to_path_buf(),
                source: e,
            })?;

        while let Some(entry) = entries
            .next_entry()
            .await
            .map_err(|e| IntegrityError::ReadDir {
                path: dir.to_path_buf(),
                source: e,
            })?
        {
            let path = entry.path();

            if path.is_dir() {
                Box::pin(self.scan_directory(&path, base_path)).await?;
            } else if path.is_file() {
                let relative_path = path.strip_prefix(base_path).unwrap_or(&path).to_path_buf();

                let checksum = compute_file_checksum(&path).await?;
                let metadata =
                    tokio::fs::metadata(&path)
                        .await
                        .map_err(|e| IntegrityError::Metadata {
                            path: path.clone(),
                            source: e,
                        })?;

                self.files.insert(
                    relative_path.to_string_lossy().to_string(),
                    FileChecksum {
                        path: relative_path,
                        checksum,
                        size: metadata.len(),
                    },
                );
            }
        }

        Ok(())
    }

    pub(crate) async fn verify(&mut self, backup_base_path: &Path) -> IntegrityResult<bool> {
        if let Some(expected_checksum) = &self.manifest_checksum {
            let manifest_path = backup_base_path.join("manifest_backup.json");
            if manifest_path.exists() {
                let actual_checksum = compute_file_checksum(&manifest_path).await?;
                if &actual_checksum != expected_checksum {
                    return Ok(false);
                }
            } else {
                return Ok(false);
            }
        }

        for file_info in self.files.values() {
            let full_path = backup_base_path.join("contents").join(&file_info.path);

            if !full_path.exists() {
                return Ok(false);
            }

            let actual_checksum = compute_file_checksum(&full_path).await?;
            if actual_checksum != file_info.checksum {
                return Ok(false);
            }

            let metadata =
                tokio::fs::metadata(&full_path)
                    .await
                    .map_err(|e| IntegrityError::Metadata {
                        path: full_path.clone(),
                        source: e,
                    })?;
            if metadata.len() != file_info.size {
                return Ok(false);
            }
        }

        self.verified = true;
        Ok(true)
    }

    pub(crate) async fn save(&self, path: &Path) -> IntegrityResult<()> {
        let json = serde_json::to_string_pretty(self).map_err(IntegrityError::Serialize)?;

        atomic_fs::async_write(path, json.as_bytes())
            .await
            .map_err(|e| IntegrityError::Save {
                path: path.to_path_buf(),
                source: e,
            })?;

        Ok(())
    }

    pub(crate) async fn load(path: &Path) -> IntegrityResult<Self> {
        if !path.exists() {
            return Err(IntegrityError::ManifestNotFound {
                path: path.to_path_buf(),
            });
        }

        let content = tokio::fs::read_to_string(path)
            .await
            .map_err(|e| IntegrityError::Read {
                path: path.to_path_buf(),
                source: e,
            })?;
        let manifest: BackupManifest =
            serde_json::from_str(&content).map_err(IntegrityError::Parse)?;

        Ok(manifest)
    }
}

async fn compute_file_checksum(path: &Path) -> IntegrityResult<String> {
    let content = tokio::fs::read(path)
        .await
        .map_err(|e| IntegrityError::ComputeChecksum {
            path: path.to_path_buf(),
            source: e,
        })?;
    let mut hasher = Sha256::new();
    hasher.update(&content);
    Ok(format!("{:x}", hasher.finalize()))
}

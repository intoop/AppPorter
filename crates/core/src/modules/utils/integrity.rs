use std::collections::HashMap;

use app_porter_utils::atomic_fs;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    pub backup_id: String,
    pub timestamp: String,
    pub app_id: String,
    pub manifest_checksum: Option<String>,
    pub files: HashMap<String, FileChecksum>,
    pub verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChecksum {
    pub path: PathBuf,
    pub checksum: String,
    pub size: u64,
}

impl BackupManifest {
    #[must_use]
    pub fn new(app_id: String) -> Self {
        Self {
            backup_id: uuid::Uuid::new_v4().to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            app_id,
            manifest_checksum: None,
            files: HashMap::new(),
            verified: false,
        }
    }

    pub async fn add_manifest(&mut self, manifest_path: &Path) -> Result<()> {
        if manifest_path.exists() {
            let checksum = compute_file_checksum(manifest_path).await?;
            self.manifest_checksum = Some(checksum);
        }
        Ok(())
    }

    pub async fn add_directory(&mut self, dir_path: &Path, base_path: &Path) -> Result<()> {
        if !dir_path.exists() {
            return Ok(());
        }

        self.scan_directory(dir_path, base_path).await?;
        Ok(())
    }

    async fn scan_directory(&mut self, dir: &Path, base_path: &Path) -> Result<()> {
        let mut entries = tokio::fs::read_dir(dir).await?;

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();

            if path.is_dir() {
                Box::pin(self.scan_directory(&path, base_path)).await?;
            } else if path.is_file() {
                let relative_path = path.strip_prefix(base_path).unwrap_or(&path).to_path_buf();

                let checksum = compute_file_checksum(&path).await?;
                let metadata = tokio::fs::metadata(&path).await?;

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

    pub async fn verify(&mut self, backup_base_path: &Path) -> Result<bool> {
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

            let metadata = tokio::fs::metadata(&full_path).await?;
            if metadata.len() != file_info.size {
                return Ok(false);
            }
        }

        self.verified = true;
        Ok(true)
    }

    pub async fn save(&self, path: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(self)?;

        atomic_fs::async_write(path, json.as_bytes()).await?;

        Ok(())
    }

    pub async fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Err(err!("Backup manifest does not exist"));
        }

        let content = tokio::fs::read_to_string(path).await?;
        let manifest: BackupManifest = serde_json::from_str(&content)?;

        Ok(manifest)
    }
}

pub async fn compute_file_checksum(path: &Path) -> Result<String> {
    let content = tokio::fs::read(path).await?;
    let mut hasher = Sha256::new();
    hasher.update(&content);
    Ok(format!("{:x}", hasher.finalize()))
}

pub async fn verify_file_integrity(path: &Path, expected_checksum: &str) -> Result<bool> {
    if !path.exists() {
        return Ok(false);
    }

    let actual_checksum = compute_file_checksum(path).await?;
    Ok(actual_checksum == expected_checksum)
}

use crate::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use super::utils::{write_and_sync, fsync_file};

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

    pub(crate) async fn add_manifest(&mut self, manifest_path: &Path) -> Result<()> {
        if manifest_path.exists() {
            let checksum = compute_file_checksum(manifest_path).await?;
            self.manifest_checksum = Some(checksum);
        }
        Ok(())
    }

    pub(crate) async fn add_directory(&mut self, dir_path: &Path, base_path: &Path) -> Result<()> {
        if !dir_path.exists() {
            return Ok(());
        }

        self.scan_directory(dir_path, base_path).await?;
        Ok(())
    }

    async fn scan_directory(&mut self, dir: &Path, base_path: &Path) -> Result<()> {
        let mut entries = fs::read_dir(dir).await?;

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();

            if path.is_dir() {
                Box::pin(self.scan_directory(&path, base_path)).await?;
            } else if path.is_file() {
                let relative_path = path.strip_prefix(base_path)
                    .unwrap_or(&path)
                    .to_path_buf();

                let checksum = compute_file_checksum(&path).await?;
                let metadata = fs::metadata(&path).await?;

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

    pub(crate) async fn verify(&mut self, backup_base_path: &Path) -> Result<bool> {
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

            let metadata = fs::metadata(&full_path).await?;
            if metadata.len() != file_info.size {
                return Ok(false);
            }
        }

        self.verified = true;
        Ok(true)
    }

    pub(crate) async fn save(&self, path: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        
        write_and_sync(path, json.as_bytes()).await?;
        fsync_file(path).await?;
        
        Ok(())
    }

    pub(crate) async fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Err(err!("Backup manifest does not exist"));
        }

        let content = fs::read_to_string(path).await?;
        let manifest: BackupManifest = serde_json::from_str(&content)?;

        Ok(manifest)
    }
}

pub(crate) async fn compute_file_checksum(path: &Path) -> Result<String> {
    let content = fs::read(path).await?;
    let mut hasher = Sha256::new();
    hasher.update(&content);
    Ok(format!("{:x}", hasher.finalize()))
}

#[allow(dead_code)]
pub(crate) async fn verify_file_integrity(path: &Path, expected_checksum: &str) -> Result<bool> {
    if !path.exists() {
        return Ok(false);
    }

    let actual_checksum = compute_file_checksum(path).await?;
    Ok(actual_checksum == expected_checksum)
}

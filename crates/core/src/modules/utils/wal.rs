use std::collections::HashMap;

use app_porter_utils::atomic_fs;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::prelude::*;

#[derive(Debug, Error)]
pub(crate) enum WalError {
    #[error("Failed to serialize WAL log to JSON")]
    Serialize(#[source] serde_json::Error),
    #[error("Failed to write WAL log to {path}")]
    Write {
        path: PathBuf,
        #[source]
        source: atomic_fs::AtomicFsError,
    },
    #[error("WAL file does not exist at {path}")]
    FileNotFound { path: PathBuf },
    #[error("Failed to read WAL file {path}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to parse WAL file {path}")]
    Parse {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("WAL checksum verification failed for {path}")]
    ChecksumFailed { path: PathBuf },
    #[error("Failed to create WAL backup directory {path}")]
    CreateDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to remove WAL file {path}")]
    RemoveFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

pub(crate) type WalResult<T> = Result<T, WalError>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct WalLog {
    pub(crate) operation_id: String,
    pub(crate) operation_type: OperationType,
    pub(crate) app_id: String,
    pub(crate) timestamp: String,
    pub(crate) entries: Vec<WalEntry>,
    pub(crate) checksum: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Copy)]
pub(crate) enum OperationType {
    Install,
    Uninstall,
    Update,
    Repair,
    Modify,
    Reinstall,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct WalEntry {
    pub(crate) sequence: usize,
    pub(crate) action: WalAction,
    pub(crate) status: WalStatus,
    pub(crate) timestamp: String,
    pub(crate) metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub(crate) enum WalAction {
    BackupManifest {
        path: PathBuf,
    },
    BackupContents {
        from: PathBuf,
        to: PathBuf,
    },
    MoveDirectory {
        from: PathBuf,
        to: PathBuf,
    },
    CopyDirectory {
        from: PathBuf,
        to: PathBuf,
    },
    RemoveDirectory {
        path: PathBuf,
    },
    CreateShortcut {
        shortcut_type: String,
        path: PathBuf,
    },
    RemoveShortcut {
        shortcut_type: String,
        path: PathBuf,
    },
    CreateRegistry {
        key: String,
    },
    RemoveRegistry {
        key: String,
    },
    AddToPath {
        paths: Vec<PathBuf>,
    },
    RemoveFromPath {
        paths: Vec<PathBuf>,
    },
    UpdateManifest {
        path: PathBuf,
    },
    UpdateOperationStatus {
        status: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Copy)]
pub(crate) enum WalStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    RolledBack,
}

impl WalStatus {
    #[must_use]
    pub(crate) fn is_safe_to_skip(self) -> bool {
        matches!(self, WalStatus::Completed)
    }
}

impl WalLog {
    #[must_use]
    pub(crate) fn new(operation_type: OperationType, app_id: String) -> Self {
        Self {
            operation_id: uuid::Uuid::new_v4().to_string(),
            operation_type,
            app_id,
            timestamp: chrono::Utc::now().to_rfc3339(),
            entries: Vec::new(),
            checksum: None,
        }
    }

    pub(crate) fn add_entry(&mut self, action: WalAction) {
        let sequence = self.entries.len();
        self.entries.push(WalEntry {
            sequence,
            action,
            status: WalStatus::Pending,
            timestamp: chrono::Utc::now().to_rfc3339(),
            metadata: HashMap::new(),
        });
    }

    pub(crate) fn update_entry_status(&mut self, sequence: usize, status: WalStatus) {
        if let Some(entry) = self.entries.get_mut(sequence) {
            entry.status = status;
            entry.timestamp = chrono::Utc::now().to_rfc3339();
        }
    }

    pub(crate) fn compute_checksum(&mut self) {
        let mut hasher = Sha256::new();
        let json = serde_json::to_string(&self.entries).unwrap_or_default();
        hasher.update(json.as_bytes());
        self.checksum = Some(format!("{:x}", hasher.finalize()));
    }

    #[must_use]
    pub(crate) fn verify_checksum(&self) -> bool {
        if let Some(stored_checksum) = &self.checksum {
            let mut hasher = Sha256::new();
            let json = serde_json::to_string(&self.entries).unwrap_or_default();
            hasher.update(json.as_bytes());
            let computed = format!("{:x}", hasher.finalize());
            &computed == stored_checksum
        } else {
            false
        }
    }

    pub(crate) async fn save(&mut self, path: &Path) -> WalResult<()> {
        self.compute_checksum();

        let json = serde_json::to_string_pretty(self)
            .map_err(WalError::Serialize)?;

        atomic_fs::async_write(path, json.as_bytes())
            .await
            .map_err(|e| WalError::Write {
                path: path.to_path_buf(),
                source: e,
            })?;

        Ok(())
    }

    pub(crate) async fn load(path: &Path) -> WalResult<Self> {
        if !path.exists() {
            return Err(WalError::FileNotFound {
                path: path.to_path_buf(),
            });
        }

        let content = tokio::fs::read_to_string(path)
            .await
            .map_err(|e| WalError::Read {
                path: path.to_path_buf(),
                source: e,
            })?;
        let log: WalLog = serde_json::from_str(&content)
            .map_err(|e| WalError::Parse {
                path: path.to_path_buf(),
                source: e,
            })?;

        if !log.verify_checksum() {
            return Err(WalError::ChecksumFailed {
                path: path.to_path_buf(),
            });
        }

        Ok(log)
    }

    #[must_use]
    pub(crate) fn get_incomplete_entries(&self) -> Vec<&WalEntry> {
        self.entries
            .iter()
            .filter(|e| e.status == WalStatus::Pending || e.status == WalStatus::InProgress)
            .collect()
    }

    #[must_use]
    pub(crate) fn get_completed_entries(&self) -> Vec<&WalEntry> {
        self.entries
            .iter()
            .filter(|e| e.status == WalStatus::Completed)
            .collect()
    }

    #[must_use]
    pub(crate) fn is_completed(&self) -> bool {
        self.entries
            .iter()
            .all(|e| e.status == WalStatus::Completed)
    }

    #[must_use]
    pub(crate) fn needs_rollback(&self) -> bool {
        self.entries
            .iter()
            .any(|e| e.status == WalStatus::Failed || e.status == WalStatus::InProgress)
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub(crate) struct WalManager {
    backup_path: PathBuf,
    wal_path: PathBuf,
}

impl WalManager {
    #[must_use]
    pub(crate) fn new(backup_path: PathBuf) -> Self {
        let wal_path = backup_path.join("operation.wal");
        Self {
            backup_path,
            wal_path,
        }
    }

    pub(crate) async fn initialize(&self) -> WalResult<()> {
        tokio::fs::create_dir_all(&self.backup_path)
            .await
            .map_err(|e| WalError::CreateDir {
                path: self.backup_path.clone(),
                source: e,
            })?;
        Ok(())
    }

    pub(crate) async fn start_operation(
        &self,
        operation_type: OperationType,
        app_id: String,
    ) -> WalResult<WalLog> {
        self.initialize().await?;

        if self.wal_path.exists() {
            let existing_log = WalLog::load(&self.wal_path).await?;
            if !existing_log.is_completed() {
                eprintln!("Warning: Found incomplete WAL log. Removing it to start new operation.");
                let _ = self.cleanup().await;
            }
        }

        let log = WalLog::new(operation_type, app_id);
        Ok(log)
    }

    pub(crate) async fn save_log(&self, log: &mut WalLog) -> WalResult<()> {
        tokio::fs::create_dir_all(&self.backup_path)
            .await
            .map_err(|e| WalError::CreateDir {
                path: self.backup_path.clone(),
                source: e,
            })?;
        log.save(&self.wal_path).await
    }

    pub(crate) async fn load_log(&self) -> WalResult<WalLog> {
        WalLog::load(&self.wal_path).await
    }

    pub(crate) async fn cleanup(&self) -> WalResult<()> {
        if self.wal_path.exists() {
            tokio::fs::remove_file(&self.wal_path)
                .await
                .map_err(|e| WalError::RemoveFile {
                    path: self.wal_path.clone(),
                    source: e,
                })?;
        }
        Ok(())
    }

    pub(crate) async fn has_pending_operation(&self) -> bool {
        if let Ok(log) = self.load_log().await {
            !log.is_completed()
        } else {
            false
        }
    }
}

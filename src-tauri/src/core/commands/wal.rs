use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct WalLog {
    pub(crate) operation_id: String,
    pub(crate) operation_type: OperationType,
    pub(crate) app_id: String,
    pub(crate) timestamp: String,
    pub(crate) entries: Vec<WalEntry>,
    pub(crate) checksum: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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
    pub(crate) sequence: u32,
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub(crate) enum WalStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    RolledBack,
}

impl WalStatus {
    pub(crate) fn can_replay(&self) -> bool {
        matches!(self, WalStatus::Pending | WalStatus::InProgress)
    }

    pub(crate) fn is_safe_to_skip(&self) -> bool {
        matches!(self, WalStatus::Completed)
    }
}

impl WalLog {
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
        let sequence = self.entries.len() as u32;
        self.entries.push(WalEntry {
            sequence,
            action,
            status: WalStatus::Pending,
            timestamp: chrono::Utc::now().to_rfc3339(),
            metadata: HashMap::new(),
        });
    }

    pub(crate) fn update_entry_status(&mut self, sequence: u32, status: WalStatus) {
        if let Some(entry) = self.entries.get_mut(sequence as usize) {
            entry.status = status;
            entry.timestamp = chrono::Utc::now().to_rfc3339();
        }
    }

    #[allow(dead_code)]
    pub(crate) fn add_entry_metadata(&mut self, sequence: u32, key: String, value: String) {
        if let Some(entry) = self.entries.get_mut(sequence as usize) {
            entry.metadata.insert(key, value);
        }
    }

    pub(crate) fn compute_checksum(&mut self) {
        let mut hasher = Sha256::new();
        let json = serde_json::to_string(&self.entries).unwrap_or_default();
        hasher.update(json.as_bytes());
        self.checksum = Some(format!("{:x}", hasher.finalize()));
    }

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

    pub(crate) async fn save(&mut self, path: &Path) -> Result<()> {
        self.compute_checksum();

        let json = serde_json::to_string_pretty(self)?;

        super::utils::write_and_sync(path, json.as_bytes()).await?;
        super::utils::fsync_file(path).await?;
        if let Some(parent) = path.parent() {
            super::utils::fsync_dir(parent).await?;
        }

        Ok(())
    }

    pub(crate) async fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Err(err!("WAL file does not exist"));
        }

        let content = fs::read_to_string(path).await?;
        let log: WalLog = serde_json::from_str(&content)?;

        if !log.verify_checksum() {
            return Err(err!("WAL checksum verification failed"));
        }

        Ok(log)
    }

    pub(crate) fn get_incomplete_entries(&self) -> Vec<&WalEntry> {
        self.entries
            .iter()
            .filter(|e| e.status == WalStatus::Pending || e.status == WalStatus::InProgress)
            .collect()
    }

    pub(crate) fn get_completed_entries(&self) -> Vec<&WalEntry> {
        self.entries
            .iter()
            .filter(|e| e.status == WalStatus::Completed)
            .collect()
    }

    pub(crate) fn is_completed(&self) -> bool {
        self.entries
            .iter()
            .all(|e| e.status == WalStatus::Completed)
    }

    pub(crate) fn needs_rollback(&self) -> bool {
        self.entries
            .iter()
            .any(|e| e.status == WalStatus::Failed || e.status == WalStatus::InProgress)
    }
}

pub(crate) struct WalManager {
    backup_path: PathBuf,
    wal_path: PathBuf,
}

impl WalManager {
    pub(crate) fn new(backup_path: PathBuf) -> Self {
        let wal_path = backup_path.join("operation.wal");
        Self {
            backup_path,
            wal_path,
        }
    }

    pub(crate) async fn initialize(&self) -> Result<()> {
        fs::create_dir_all(&self.backup_path).await?;
        Ok(())
    }

    pub(crate) async fn start_operation(
        &self,
        operation_type: OperationType,
        app_id: String,
    ) -> Result<WalLog> {
        self.initialize().await?;

        if self.wal_path.exists() {
            let existing_log = WalLog::load(&self.wal_path).await?;
            if !existing_log.is_completed() {
                return Err(err!(
                    "Previous operation incomplete. Please recover or rollback first."
                ));
            }
        }

        let log = WalLog::new(operation_type, app_id);
        Ok(log)
    }

    pub(crate) async fn save_log(&self, log: &mut WalLog) -> Result<()> {
        log.save(&self.wal_path).await
    }

    pub(crate) async fn load_log(&self) -> Result<WalLog> {
        WalLog::load(&self.wal_path).await
    }

    pub(crate) async fn cleanup(&self) -> Result<()> {
        if self.wal_path.exists() {
            fs::remove_file(&self.wal_path).await?;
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

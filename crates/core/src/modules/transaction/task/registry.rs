use appporter_shared::types::Scope;
use async_trait::async_trait;
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

use super::{
    TaskCommit, TaskExecute, TaskInverseCommit, TaskInverseExecute, TransactionError,
    TransactionResult,
};
use crate::prelude::*;

#[derive(Debug, Error)]
pub(crate) enum RegistryError {
    #[error("Failed to open registry key {key} for {scope}")]
    OpenKey {
        key: String,
        scope: String,
        #[source]
        source: anyhow::Error,
    },
    #[error("Failed to create registry key {key} for {scope}")]
    CreateKey {
        key: String,
        scope: String,
        #[source]
        source: anyhow::Error,
    },
    #[error("Failed to set registry value {value} in key {key}")]
    SetValue {
        key: String,
        value: String,
        #[source]
        source: anyhow::Error,
    },
    #[error("Failed to remove registry tree {key}")]
    RemoveTree {
        key: String,
        #[source]
        source: anyhow::Error,
    },
}

pub(crate) type RegistryResult<T> = Result<T, RegistryError>;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum RegistryTask {
    Create {
        key_path: RegistryKeyPath,
        value: Vec<(String, String)>,
    },
    Remove {
        key_path: RegistryKeyPath,
    },
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum RegistryKeyPath {
    Uninstall { scope: Scope, name: String },
    Custom { scope: Scope, path: String },
}

#[derive(Debug)]
struct RegistryCommit {
    task: RegistryTask,
}

#[async_trait]
impl TaskCommit for RegistryCommit {
    async fn commit(self: Box<Self>) -> TransactionResult<()> {
        match self.task {
            RegistryTask::Create { key_path, value } => {
                let key = key_path
                    .resolve()
                    .map_err(TransactionError::CreateRegistry)?;

                for (k, v) in value {
                    key.set_string(&k, &v)
                        .map_err(|e| RegistryError::SetValue {
                            key: key_path.path(),
                            value: k,
                            source: e.into(),
                        })
                        .map_err(TransactionError::CreateRegistry)?;
                }
            }
            RegistryTask::Remove { key_path } => {
                let path = key_path.path();
                match key_path.scope() {
                    Scope::CurrentUser => CURRENT_USER.remove_tree(&path),
                    Scope::AllUsers => LOCAL_MACHINE.remove_tree(&path),
                }
                .map_err(|e| RegistryError::RemoveTree {
                    key: path,
                    source: e.into(),
                })
                .map_err(TransactionError::RemoveRegistry)?;
            }
        }
        Ok(())
    }
}

#[async_trait]
impl TaskExecute for RegistryTask {
    async fn prepare(&self) -> TransactionResult<Box<dyn TaskCommit>> {
        Ok(Box::new(RegistryCommit { task: self.clone() }))
    }
}

#[derive(Debug)]
enum RegistryInverseCommit {
    Restore {
        key_path: RegistryKeyPath,
        old_values: Vec<(String, Option<String>)>,
        key_existed_before: bool,
    },
    None,
}

#[async_trait]
impl TaskInverseCommit for RegistryInverseCommit {
    async fn commit_inverse(self: Box<Self>) -> TransactionResult<()> {
        match *self {
            RegistryInverseCommit::Restore {
                key_path,
                old_values,
                key_existed_before,
            } => {
                if !key_existed_before {
                    let path = key_path.path();
                    match key_path.scope() {
                        Scope::CurrentUser => CURRENT_USER.remove_tree(&path),
                        Scope::AllUsers => LOCAL_MACHINE.remove_tree(&path),
                    }
                    .map_err(|e| RegistryError::RemoveTree {
                        key: path,
                        source: e.into(),
                    })
                    .map_err(TransactionError::RemoveRegistry)?;
                } else {
                    let key = key_path
                        .resolve()
                        .map_err(TransactionError::CreateRegistry)?;
                    for (k, v) in old_values {
                        if let Some(val) = v {
                            key.set_string(&k, &val)
                                .map_err(|e| RegistryError::SetValue {
                                    key: key_path.path(),
                                    value: k.clone(),
                                    source: e.into(),
                                })
                                .map_err(TransactionError::CreateRegistry)?;
                        } else {
                            let _ = key.remove_value(&k);
                        }
                    }
                }
            }
            RegistryInverseCommit::None => {}
        }
        Ok(())
    }
}

#[async_trait]
impl TaskInverseExecute for RegistryTask {
    async fn prepare_inverse(&self) -> TransactionResult<Box<dyn TaskInverseCommit>> {
        match self {
            RegistryTask::Create { key_path, value } => {
                let key_opt = key_path.open().map_err(TransactionError::CreateRegistry)?;
                let mut old_values = Vec::new();
                let key_existed_before = key_opt.is_some();

                if let Some(key) = key_opt {
                    for (k, _) in value {
                        let old_val = key.get_string(k).ok();
                        old_values.push((k.clone(), old_val));
                    }
                }

                Ok(Box::new(RegistryInverseCommit::Restore {
                    key_path: key_path.clone(),
                    old_values,
                    key_existed_before,
                }))
            }
            RegistryTask::Remove { .. } => Ok(Box::new(RegistryInverseCommit::None)),
        }
    }
}

impl RegistryKeyPath {
    fn open(&self) -> RegistryResult<Option<Key>> {
        let path = self.path();
        let scope = self.scope();

        let result = match scope {
            Scope::CurrentUser => CURRENT_USER.open(&path),
            Scope::AllUsers => LOCAL_MACHINE.open(&path),
        };

        match result {
            Ok(key) => Ok(Some(key)),
            Err(_) => Ok(None),
        }
    }

    fn path(&self) -> String {
        match self {
            RegistryKeyPath::Uninstall { name, .. } => {
                format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}")
            }
            RegistryKeyPath::Custom { path, .. } => path.clone(),
        }
    }

    fn scope(&self) -> Scope {
        match self {
            RegistryKeyPath::Uninstall { scope, .. } | RegistryKeyPath::Custom { scope, .. } => {
                *scope
            }
        }
    }

    fn resolve(&self) -> RegistryResult<Key> {
        let path = self.path();
        let scope = self.scope();

        match scope {
            Scope::CurrentUser => {
                CURRENT_USER
                    .create(&path)
                    .map_err(|e| RegistryError::CreateKey {
                        key: path,
                        scope: "current_user".to_string(),
                        source: e.into(),
                    })
            }
            Scope::AllUsers => LOCAL_MACHINE
                .create(&path)
                .map_err(|e| RegistryError::CreateKey {
                    key: path,
                    scope: "all_users".to_string(),
                    source: e.into(),
                }),
        }
    }
}

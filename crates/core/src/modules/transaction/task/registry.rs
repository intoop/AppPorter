use std::collections::HashMap;

use appporter_shared::types::Scope;
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

use super::*;
use crate::{
    modules::transaction::registry::{RegistryError, RegistryResult},
    prelude::*,
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(super) enum RegistryTask {
    Create {
        key_path: RegistryKeyPath,
        value: HashMap<String, String>,
    },
    Remove {
        key_path: RegistryKeyPath,
    },
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(super) enum RegistryKeyPath {
    Uninstall { scope: Scope, name: String },
    Custom { scope: Scope, path: String },
}

impl RegistryTask {
    pub(super) fn execute(&self) -> TransactionResult<()> {
        match self {
            RegistryTask::Create { key_path, value } => {
                let key = key_path
                    .resolve()
                    .map_err(TransactionError::CreateRegistry)?;

                for (k, v) in value {
                    key.set_string(k, v)
                        .map_err(|e| RegistryError::SetValue {
                            key: key_path.path(),
                            value: k.clone(),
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

impl RegistryKeyPath {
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

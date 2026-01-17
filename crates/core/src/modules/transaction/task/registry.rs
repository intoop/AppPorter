use async_trait::async_trait;
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

use super::{TaskCommit, TaskExecute, TaskInverseCommit, TaskInverseExecute};
use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum Registry {
    #[serde(rename = "registry.create")]
    Create {
        key_path: RegistryKeyPath,
        value: Vec<(String, String)>,
    },
    #[serde(rename = "registry.remove")]
    Remove { key_path: RegistryKeyPath },
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum RegistryKeyPath {
    Uninstall { scope: Scope, name: String },
    Custom { scope: Scope, path: String },
}

#[derive(Debug)]
struct RegistryCommit {
    task: Registry,
}

#[async_trait]
impl TaskCommit for RegistryCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        match self.task {
            Registry::Create { key_path, value } => {
                let key = key_path
                    .resolve()
                    .context("Failed to create registry entry")?;

                for (k, v) in value {
                    key.set_string(&k, &v).with_context(|| {
                        format!(
                            "Failed to set registry value {} in key {}",
                            k,
                            key_path.path()
                        )
                    })?;
                }
            }
            Registry::Remove { key_path } => {
                let path = key_path.path();
                match key_path.scope() {
                    Scope::CurrentUser => CURRENT_USER.remove_tree(&path),
                    Scope::AllUsers => LOCAL_MACHINE.remove_tree(&path),
                }
                .with_context(|| format!("Failed to remove registry tree {path}"))?;
            }
        }
        Ok(())
    }
}

#[async_trait]
impl TaskExecute for Registry {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit>> {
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
    async fn commit_inverse(self: Box<Self>) -> Result<()> {
        match *self {
            RegistryInverseCommit::Restore {
                key_path,
                old_values,
                key_existed_before,
            } => {
                if key_existed_before {
                    let key = key_path
                        .resolve()
                        .context("Failed to resolve registry key for restoration")?;
                    for (k, v) in old_values {
                        if let Some(val) = v {
                            key.set_string(&k, &val).with_context(|| {
                                format!(
                                    "Failed to restore registry value {k} in key {}",
                                    key_path.path()
                                )
                            })?;
                        } else {
                            let _ = key.remove_value(&k);
                        }
                    }
                } else {
                    let path = key_path.path();
                    match key_path.scope() {
                        Scope::CurrentUser => CURRENT_USER.remove_tree(&path),
                        Scope::AllUsers => LOCAL_MACHINE.remove_tree(&path),
                    }
                    .with_context(|| format!("Failed to remove registry tree {path}"))?;
                }
            }
            RegistryInverseCommit::None => {}
        }
        Ok(())
    }
}

#[async_trait]
impl TaskInverseExecute for Registry {
    async fn prepare_inverse(&self) -> Result<Box<dyn TaskInverseCommit>> {
        match self {
            Registry::Create { key_path, value } => {
                let key_opt = key_path.open();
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
            Registry::Remove { .. } => Ok(Box::new(RegistryInverseCommit::None)),
        }
    }
}

impl RegistryKeyPath {
    fn open(&self) -> Option<Key> {
        let path = self.path();
        let scope = self.scope();

        let result = match scope {
            Scope::CurrentUser => CURRENT_USER.open(&path),
            Scope::AllUsers => LOCAL_MACHINE.open(&path),
        };

        result.ok()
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

    fn resolve(&self) -> Result<Key> {
        let path = self.path();
        let scope = self.scope();

        match scope {
            Scope::CurrentUser => CURRENT_USER
                .create(&path)
                .with_context(|| format!("Failed to create registry key {path} in CURRENT_USER")),
            Scope::AllUsers => LOCAL_MACHINE
                .create(&path)
                .with_context(|| format!("Failed to create registry key {path} in LOCAL_MACHINE")),
        }
    }
}

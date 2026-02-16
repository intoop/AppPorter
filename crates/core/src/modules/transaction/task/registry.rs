use async_trait::async_trait;
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

use super::{
    Forward, ForwardHandle, Inverse, InverseHandle, TaskCommit, TaskPrepare,
    TaskRollbackForward, TaskRollbackInverse,
};
use crate::{
    prelude::*,
    transaction::task::{TaskHandle, TaskMode},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum Registry<M: TaskMode> {
    #[serde(rename = "registry.create")]
    Create(Create<M>),
    #[serde(rename = "registry.remove")]
    Remove(Remove<M>),
}

#[async_trait]
impl TaskPrepare<Forward> for Registry<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Registry::Create(task) => task.prepare().await,
            Registry::Remove(task) => task.prepare().await,
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Registry<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Registry::Create(task) => task.prepare().await,
            Registry::Remove(task) => task.prepare().await,
        }
    }
}

#[async_trait]
impl TaskRollbackForward for Registry<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            Registry::Create(task) => task.get_rollback_task().await,
            Registry::Remove(task) => task.get_rollback_task().await,
        }
    }
}

#[async_trait]
impl TaskRollbackInverse for Registry<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            Registry::Create(task) => task.get_rollback_task().await,
            Registry::Remove(task) => task.get_rollback_task().await,
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum RegistryKeyPath {
    Uninstall { scope: Scope, name: String },
    Custom { scope: Scope, path: String },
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

    fn create(&self) -> Result<Key> {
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

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
struct Create<M: TaskMode> {
    task_mode: std::marker::PhantomData<M>,
    key_path: RegistryKeyPath,
    value: Vec<(String, String)>,
}

#[async_trait]
impl TaskPrepare<Forward> for Create<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        Ok(ForwardHandle::RegistryCreate(CreateForwardHandle {
            task: self.clone(),
        }))
    }
}

#[derive(Debug)]
pub struct CreateForwardHandle {
    task: Create<Forward>,
}

#[async_trait]
impl TaskCommit<Forward> for CreateForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        let Create {
            task_mode: _,
            key_path,
            value,
        } = self.task;

        let key = key_path
            .create()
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
        Ok(())
    }
}

#[async_trait]
impl TaskRollbackForward for Create<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            Create {
                task_mode: _,
                key_path,
                value,
            } => {
                let key_opt = key_path.open();
                let mut old_values = Vec::new();
                let key_existed_before = key_opt.is_some();

                if let Some(key) = key_opt {
                    for (k, _) in value {
                        let old_val = key.get_string(k).ok();
                        old_values.push((k.clone(), old_val));
                    }
                }

                Ok(super::Task::Registry(Registry::Create(Create {
                    task_mode: std::marker::PhantomData,
                    key_path: key_path.clone(),
                    value: vec![
                        ("__key_existed".to_string(), key_existed_before.to_string()),
                        (
                            "__old_values".to_string(),
                            serde_json::to_string(&old_values)?,
                        ),
                    ],
                })))
            }
        }
    }
}

#[async_trait]
impl TaskRollbackInverse for Create<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            Create {
                task_mode: _,
                key_path,
                value,
            } => {
                let key_existed_before = value
                    .iter()
                    .find(|(k, _)| k == "__key_existed")
                    .and_then(|(_, v)| v.parse::<bool>().ok())
                    .unwrap_or(false);

                let old_values: Vec<(String, Option<String>)> = value
                    .iter()
                    .find(|(k, _)| k == "__old_values")
                    .and_then(|(_, v)| serde_json::from_str(v).ok())
                    .unwrap_or_default();

                if key_existed_before {
                    let restore_values: Vec<(String, String)> = old_values
                        .into_iter()
                        .filter_map(|(k, v)| v.map(|val| (k, val)))
                        .collect();

                    Ok(super::Task::Registry(Registry::Create(Create {
                        task_mode: std::marker::PhantomData,
                        key_path: key_path.clone(),
                        value: restore_values,
                    })))
                } else {
                    Ok(super::Task::Registry(Registry::Remove(Remove {
                        task_mode: std::marker::PhantomData,
                        key_path: key_path.clone(),
                    })))
                }
            }
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
struct Remove<M: TaskMode> {
    task_mode: std::marker::PhantomData<M>,
    key_path: RegistryKeyPath,
}

#[async_trait]
impl TaskPrepare<Forward> for Remove<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        Ok(ForwardHandle::RegistryRemove(RemoveForwardHandle {
            task: self.clone(),
        }))
    }
}

#[derive(Debug)]
pub struct RemoveForwardHandle {
    task: Remove<Forward>,
}

#[async_trait]
impl TaskCommit<Forward> for RemoveForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        let Remove {
            task_mode: _,
            key_path,
        } = self.task;

        let path = key_path.path();
        match key_path.scope() {
            Scope::CurrentUser => CURRENT_USER.remove_tree(&path),
            Scope::AllUsers => LOCAL_MACHINE.remove_tree(&path),
        }
        .with_context(|| format!("Failed to remove registry tree {path}"))?;
        Ok(())
    }
}

#[async_trait]
impl TaskRollbackForward for Remove<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            Remove {
                task_mode: _,
                key_path,
            } => {
                let key_opt = key_path.open();
                let mut old_values = Vec::new();
                let key_existed_before = key_opt.is_some();

                if let Some(key) = key_opt {
                    if let Ok(value_names) = key.keys() {
                        for value_name in value_names {
                            if let Ok(val) = key.get_string(&value_name) {
                                old_values.push((value_name, Some(val)));
                            }
                        }
                    }
                }

                Ok(super::Task::Registry(Registry::Create(Create {
                    task_mode: std::marker::PhantomData,
                    key_path: key_path.clone(),
                    value: vec![
                        ("__key_existed".to_string(), key_existed_before.to_string()),
                        (
                            "__old_values".to_string(),
                            serde_json::to_string(&old_values)?,
                        ),
                    ],
                })))
            }
        }
    }
}

#[async_trait]
impl TaskRollbackInverse for Remove<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            Remove {
                task_mode: _,
                key_path,
            } => Ok(super::Task::Registry(Registry::Remove(Remove {
                task_mode: std::marker::PhantomData,
                key_path: key_path.clone(),
            }))),
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Create<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Create {
                task_mode: _,
                key_path,
                value,
            } => {
                let key_existed_before = value
                    .iter()
                    .find(|(k, _)| k == "__key_existed")
                    .and_then(|(_, v)| v.parse::<bool>().ok())
                    .unwrap_or(false);

                let old_values: Vec<(String, Option<String>)> = value
                    .iter()
                    .find(|(k, _)| k == "__old_values")
                    .and_then(|(_, v)| serde_json::from_str(v).ok())
                    .unwrap_or_default();

                Ok(InverseHandle::RegistryCreate(InverseCreateHandle {
                    key_path: key_path.clone(),
                    old_values,
                    key_existed_before,
                }))
            }
        }
    }
}

#[derive(Debug)]
pub struct InverseCreateHandle {
    key_path: RegistryKeyPath,
    old_values: Vec<(String, Option<String>)>,
    key_existed_before: bool,
}

#[async_trait]
impl TaskCommit<Inverse> for InverseCreateHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if self.key_existed_before {
            let key = self
                .key_path
                .create()
                .context("Failed to resolve registry key for restoration")?;
            for (k, v) in self.old_values {
                if let Some(val) = v {
                    key.set_string(&k, &val).with_context(|| {
                        format!(
                            "Failed to restore registry value {k} in key {}",
                            self.key_path.path()
                        )
                    })?;
                } else {
                    let _ = key.remove_value(&k);
                }
            }
        } else {
            let path = self.key_path.path();
            match self.key_path.scope() {
                Scope::CurrentUser => CURRENT_USER.remove_tree(&path),
                Scope::AllUsers => LOCAL_MACHINE.remove_tree(&path),
            }
            .with_context(|| format!("Failed to remove registry tree {path}"))?;
        }
        Ok(())
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Remove<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        Ok(InverseHandle::RegistryRemove(InverseRemoveHandle {}))
    }
}

#[derive(Debug)]
pub struct InverseRemoveHandle {}

#[async_trait]
impl TaskCommit<Inverse> for InverseRemoveHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        Ok(())
    }
}

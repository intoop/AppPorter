use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

use crate::{
    prelude::*,
    transaction::tasks::{
        TaskList, Handle, Task, TaskDirection, HandleList, impl_task_category, impl_handle_category,
    },
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Registry {
    #[serde(rename = "registry.create")]
    Create(RegistryCreate),
    #[serde(rename = "registry.remove")]
    Remove(Remove),
}
impl_task_category!(Registry { Create, Remove });

#[derive(Debug)]
pub(crate) enum RegistryHandle {
    CreateForward(Box<CreateForwardHandle>),
    CreateInverse(Box<CreateInverseHandle>),
    RemoveForward(Box<RemoveForwardHandle>),
    RemoveInverse(Box<RemoveInverseHandle>),
}
impl_handle_category!(RegistryHandle {
    CreateForward,
    CreateInverse,
    RemoveForward,
    RemoveInverse
});

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum RegistryKeyPath {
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
pub(crate) struct RegistryCreate {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    direction: Option<TaskDirection>,
    key_path: RegistryKeyPath,
    value: Vec<(String, String)>,
}

#[async_trait]
impl Task for RegistryCreate {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<TaskList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let key_opt = self.key_path.open();
                let mut old_values = Vec::new();
                let key_existed_before = key_opt.is_some();

                if let Some(key) = key_opt {
                    for (k, _) in &self.value {
                        let old_val = key.get_string(k).ok();
                        old_values.push((k.clone(), old_val));
                    }
                }

                Ok(TaskList::Registry(Registry::Create(RegistryCreate {
                    direction: Some(TaskDirection::Inverse),
                    key_path: self.key_path.clone(),
                    value: vec![
                        ("__key_existed".to_owned(), key_existed_before.to_string()),
                        (
                            "__old_values".to_owned(),
                            serde_json::to_string(&old_values)?,
                        ),
                    ],
                })))
            }
            TaskDirection::Inverse => {
                let key_existed_before = self
                    .value
                    .iter()
                    .find(|(k, _)| k == "__key_existed")
                    .and_then(|(_, v)| v.parse::<bool>().ok())
                    .unwrap_or(false);

                let old_values: Vec<(String, Option<String>)> = self
                    .value
                    .iter()
                    .find(|(k, _)| k == "__old_values")
                    .and_then(|(_, v)| serde_json::from_str(v).ok())
                    .unwrap_or_default();

                if key_existed_before {
                    let restore_values: Vec<(String, String)> = old_values
                        .into_iter()
                        .filter_map(|(k, v)| v.map(|val| (k, val)))
                        .collect();

                    Ok(TaskList::Registry(Registry::Create(RegistryCreate {
                        direction: None,
                        key_path: self.key_path.clone(),
                        value: restore_values,
                    })))
                } else {
                    Ok(TaskList::Registry(Registry::Remove(Remove {
                        direction: None,
                        key_path: self.key_path.clone(),
                    })))
                }
            }
        }
    }

    async fn prepare(&self) -> Result<HandleList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => Ok(HandleList::Registry(RegistryHandle::CreateForward(
                Box::from(CreateForwardHandle { task: self.clone() }),
            ))),
            TaskDirection::Inverse => {
                let key_existed_before = self
                    .value
                    .iter()
                    .find(|(k, _)| k == "__key_existed")
                    .and_then(|(_, v)| v.parse::<bool>().ok())
                    .unwrap_or(false);

                let old_values: Vec<(String, Option<String>)> = self
                    .value
                    .iter()
                    .find(|(k, _)| k == "__old_values")
                    .and_then(|(_, v)| serde_json::from_str(v).ok())
                    .unwrap_or_default();

                Ok(HandleList::Registry(RegistryHandle::CreateInverse(
                    Box::from(CreateInverseHandle {
                        key_path: self.key_path.clone(),
                        old_values,
                        key_existed_before,
                    }),
                )))
            }
        }
    }
}

#[derive(Debug)]
pub(crate) struct CreateForwardHandle {
    task: RegistryCreate,
}

#[async_trait]
impl Handle for CreateForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        let RegistryCreate {
            direction: _,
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

#[derive(Debug)]
pub(crate) struct CreateInverseHandle {
    key_path: RegistryKeyPath,
    old_values: Vec<(String, Option<String>)>,
    key_existed_before: bool,
}

#[async_trait]
impl Handle for CreateInverseHandle {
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

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct Remove {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    direction: Option<TaskDirection>,
    key_path: RegistryKeyPath,
}

#[async_trait]
impl Task for Remove {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<TaskList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let key_opt = self.key_path.open();
                let mut old_values = Vec::new();
                let key_existed_before = key_opt.is_some();

                if let Some(key) = key_opt
                    && let Ok(value_names) = key.keys()
                {
                    for value_name in value_names {
                        if let Ok(val) = key.get_string(&value_name) {
                            old_values.push((value_name, Some(val)));
                        }
                    }
                }

                Ok(TaskList::Registry(Registry::Create(RegistryCreate {
                    direction: Some(TaskDirection::Inverse),
                    key_path: self.key_path.clone(),
                    value: vec![
                        ("__key_existed".to_owned(), key_existed_before.to_string()),
                        (
                            "__old_values".to_owned(),
                            serde_json::to_string(&old_values)?,
                        ),
                    ],
                })))
            }
            TaskDirection::Inverse => Ok(TaskList::Registry(Registry::Remove(Remove {
                direction: None,
                key_path: self.key_path.clone(),
            }))),
        }
    }

    async fn prepare(&self) -> Result<HandleList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => Ok(HandleList::Registry(RegistryHandle::RemoveForward(
                Box::from(RemoveForwardHandle { task: self.clone() }),
            ))),
            TaskDirection::Inverse => Ok(HandleList::Registry(RegistryHandle::RemoveInverse(
                Box::from(RemoveInverseHandle {}),
            ))),
        }
    }
}

#[derive(Debug)]
pub(crate) struct RemoveForwardHandle {
    task: Remove,
}

#[async_trait]
impl Handle for RemoveForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        let Remove {
            direction: _,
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

#[derive(Debug)]
pub(crate) struct RemoveInverseHandle {}

#[async_trait]
impl Handle for RemoveInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        Ok(())
    }
}

use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

use crate::{
    prelude::*,
    transaction::{
        progress::TaskProgressWeight,
        tasks::{Handle, HandleList, Task, TaskList},
    },
};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum KeyPath {
    Uninstall { scope: Scope, name: String },
    Custom { scope: Scope, path: String },
}

impl KeyPath {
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
            KeyPath::Uninstall { name, .. } => {
                format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}")
            }
            KeyPath::Custom { path, .. } => path.clone(),
        }
    }

    fn scope(&self) -> Scope {
        match self {
            KeyPath::Uninstall { scope, .. } | KeyPath::Custom { scope, .. } => *scope,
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

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "RegistryCreate")]
pub(crate) struct Create {
    key_path: KeyPath,
    value: Vec<(String, String)>,
}

#[async_trait]
impl Task for Create {
    fn progress_weight(&self) -> TaskProgressWeight {
        let value_weight = registry_value_weight(self.value.len());

        TaskProgressWeight {
            get_rollback_task: value_weight,
            prepare: 0.01,
            execute: value_weight,
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        let key_opt = self.key_path.open();
        let mut old_values = Vec::new();
        let key_existed_before = key_opt.is_some();

        if let Some(key) = key_opt {
            for (k, _) in &self.value {
                let old_val = key.get_string(k).ok();
                old_values.push((k.clone(), old_val));
            }
        }

        Ok(TaskList::RegistryCreateInverse(CreateInverse {
            key_path: self.key_path,
            old_values,
            key_existed_before,
        }))
    }

    async fn prepare(self) -> Result<HandleList> {
        Ok(HandleList::RegistryCreate(Box::from(CreateHandle {
            task: self,
        })))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct CreateInverse {
    key_path: KeyPath,
    old_values: Vec<(String, Option<String>)>,
    key_existed_before: bool,
}

#[async_trait]
impl Task for CreateInverse {
    fn progress_weight(&self) -> TaskProgressWeight {
        let value_weight = registry_value_weight(self.old_values.len());

        TaskProgressWeight {
            get_rollback_task: 0.01,
            prepare: 0.01,
            execute: if self.key_existed_before {
                value_weight
            } else {
                0.08
            },
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Noop(crate::transaction::tasks::NoopTask))
    }

    async fn prepare(self) -> Result<HandleList> {
        Ok(HandleList::RegistryCreateInverse(Box::from(
            CreateInverseHandle {
                key_path: self.key_path,
                old_values: self.old_values,
                key_existed_before: self.key_existed_before,
            },
        )))
    }
}

#[derive(Debug)]
pub(crate) struct CreateHandle {
    task: Create,
}

#[async_trait]
impl Handle for CreateHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        let Create { key_path, value } = self.task;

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
    key_path: KeyPath,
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

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "RegistryRemove")]
pub(crate) struct Remove {
    key_path: KeyPath,
}

#[async_trait]
impl Task for Remove {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.15,
            prepare: 0.01,
            execute: 0.12,
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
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

        Ok(TaskList::RegistryCreateInverse(CreateInverse {
            key_path: self.key_path,
            old_values,
            key_existed_before,
        }))
    }

    async fn prepare(self) -> Result<HandleList> {
        Ok(HandleList::RegistryRemove(Box::from(RemoveHandle {
            task: self,
        })))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct RemoveInverse;

#[async_trait]
impl Task for RemoveInverse {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.01,
            prepare: 0.01,
            execute: 0.01,
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Noop(crate::transaction::tasks::NoopTask))
    }

    async fn prepare(self) -> Result<HandleList> {
        Ok(HandleList::RegistryRemoveInverse(Box::from(
            RemoveInverseHandle {},
        )))
    }
}

#[derive(Debug)]
pub(crate) struct RemoveHandle {
    task: Remove,
}

#[async_trait]
impl Handle for RemoveHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        let Remove { key_path } = self.task;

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

fn registry_value_weight(value_count: usize) -> f64 {
    let capped_value_count = u32::try_from(value_count.min(32)).unwrap_or(32);

    0.03 + f64::from(capped_value_count) * 0.01
}

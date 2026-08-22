use crate::{
    prelude::*,
    resource::windows::reg::value::Type,
    task::{Handle, HandleKind, Kind, Task, windows::reg::value},
    transaction::progress::TaskProgressWeight,
};
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "RegKeyCreate")]
pub(crate) struct Create {
    pub(crate) scope: Scope,
    pub(crate) path: String,
    pub(crate) values: Vec<(String, Type)>,
}
#[async_trait]
impl Kind for Create {
    fn progress_weight(&self) -> TaskProgressWeight {
        let weight = value_weight(self.values.len());

        TaskProgressWeight {
            get_rollback_task: weight,
            prepare: 0.01,
            execute: weight,
        }
    }

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        let Some(key) = open(self.scope, &self.path) else {
            return Ok(Some(Task::RegKeyDelete(Delete {
                scope: self.scope,
                path: self.path,
            })));
        };

        Ok(Some(Task::RegKeyCreate(Self {
            values: snapshot(&key),
            ..self
        })))
    }

    async fn prepare(self) -> Result<Handle> {
        Ok(Handle::RegKeyCreate(Box::from(CreateHandle { task: self })))
    }
}

#[derive(Debug)]
pub(crate) struct CreateHandle {
    task: Create,
}
#[async_trait]
impl HandleKind for CreateHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        let Create {
            scope,
            path,
            values,
        } = self.task;

        let key = create(scope, &path)?;
        for (name, data) in values {
            value::set(&key, &name, &data)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "RegKeyDelete")]
pub(crate) struct Delete {
    pub(crate) scope: Scope,
    pub(crate) path: String,
}
#[async_trait]
impl Kind for Delete {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.15,
            prepare: 0.01,
            execute: 0.12,
        }
    }

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        let Some(key) = open(self.scope, &self.path) else {
            return Ok(None);
        };

        Ok(Some(Task::RegKeyCreate(Create {
            scope: self.scope,
            path: self.path,
            values: snapshot(&key),
        })))
    }

    async fn prepare(self) -> Result<Handle> {
        Ok(Handle::RegKeyDelete(Box::from(DeleteHandle { task: self })))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteHandle {
    task: Delete,
}
#[async_trait]
impl HandleKind for DeleteHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        let Delete { scope, path } = self.task;

        match scope {
            Scope::CurrentUser => CURRENT_USER.remove_tree(&path),
            Scope::AllUsers => LOCAL_MACHINE.remove_tree(&path),
        }
        .code(Error::Unknown)?;
        Ok(())
    }
}

pub(crate) fn open(scope: Scope, path: &str) -> Option<Key> {
    match scope {
        Scope::CurrentUser => CURRENT_USER.open(path).ok(),
        Scope::AllUsers => LOCAL_MACHINE.open(path).ok(),
    }
}

pub(crate) fn create(scope: Scope, path: &str) -> Result<Key> {
    match scope {
        Scope::CurrentUser => CURRENT_USER.create(path).code(Error::Unknown),
        Scope::AllUsers => LOCAL_MACHINE.create(path).code(Error::Unknown),
    }
}

fn snapshot(key: &Key) -> Vec<(String, Type)> {
    let Ok(names) = key.values() else {
        return Vec::new();
    };

    names
        .filter_map(|(name, _)| value::get(key, &name).map(|data| (name, data)))
        .collect()
}

fn value_weight(value_count: usize) -> f64 {
    let capped_value_count = u32::try_from(value_count.min(32)).unwrap_or(32);

    0.03 + f64::from(capped_value_count) * 0.01
}

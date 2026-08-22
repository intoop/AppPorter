use crate::{
    prelude::*,
    resource::windows::reg::value::Type,
    task::{Handle, HandleKind, Kind, Task, windows::reg::key},
    transaction::progress::TaskProgressWeight,
};
use windows_registry::Key;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "RegValueSet")]
pub(crate) struct Set {
    pub(crate) scope: Scope,
    pub(crate) path: String,
    pub(crate) name: String,
    pub(crate) data: Type,
}
#[async_trait]
impl Kind for Set {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.04,
            prepare: 0.01,
            execute: 0.04,
        }
    }

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        let old = key::open(self.scope, &self.path).and_then(|key| get(&key, &self.name));

        Ok(Some(match old {
            Some(data) => Task::RegValueSet(Self { data, ..self }),
            None => Task::RegValueRemove(Remove {
                scope: self.scope,
                path: self.path,
                name: self.name,
            }),
        }))
    }

    async fn prepare(self) -> Result<Handle> {
        Ok(Handle::RegValueSet(Box::from(SetHandle { task: self })))
    }
}

#[derive(Debug)]
pub(crate) struct SetHandle {
    task: Set,
}
#[async_trait]
impl HandleKind for SetHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        let Set {
            scope,
            path,
            name,
            data,
        } = self.task;

        set(&key::create(scope, &path)?, &name, &data)
    }
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "RegValueRemove")]
pub(crate) struct Remove {
    pub(crate) scope: Scope,
    pub(crate) path: String,
    pub(crate) name: String,
}
#[async_trait]
impl Kind for Remove {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.04,
            prepare: 0.01,
            execute: 0.04,
        }
    }

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        let Some(data) = key::open(self.scope, &self.path).and_then(|key| get(&key, &self.name))
        else {
            return Ok(None);
        };

        Ok(Some(Task::RegValueSet(Set {
            scope: self.scope,
            path: self.path,
            name: self.name,
            data,
        })))
    }

    async fn prepare(self) -> Result<Handle> {
        Ok(Handle::RegValueRemove(Box::from(RemoveHandle {
            task: self,
        })))
    }
}

#[derive(Debug)]
pub(crate) struct RemoveHandle {
    task: Remove,
}
#[async_trait]
impl HandleKind for RemoveHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        let Remove { scope, path, name } = self.task;

        let Some(key) = key::open(scope, &path) else {
            return Ok(());
        };
        key.remove_value(&name).code(Error::Unknown)?;
        Ok(())
    }
}

pub(crate) fn get(key: &Key, name: &str) -> Option<Type> {
    let value = key.get_value(name).ok()?;

    Some(match value.ty() {
        windows_registry::Type::String => Type::Sz(String::try_from(value).ok()?),
        windows_registry::Type::ExpandString => Type::ExpandSz(String::try_from(value).ok()?),
        windows_registry::Type::MultiString => Type::MultiSz(Vec::try_from(value).ok()?),
        windows_registry::Type::U32 => Type::Dword(u32::try_from(value).ok()?),
        windows_registry::Type::U64 => Type::Qword(u64::try_from(value).ok()?),
        _ => Type::Binary(value.to_vec()),
    })
}

pub(crate) fn set(key: &Key, name: &str, data: &Type) -> Result<()> {
    match data {
        Type::Sz(data) => key.set_string(name, data),
        Type::ExpandSz(data) => key.set_expand_string(name, data),
        Type::MultiSz(data) => {
            key.set_multi_string(name, &data.iter().map(String::as_str).collect::<Vec<_>>())
        }
        Type::Dword(data) => key.set_u32(name, *data),
        Type::Qword(data) => key.set_u64(name, *data),
        Type::Binary(data) => key.set_bytes(name, windows_registry::Type::Bytes, data),
    }
    .code(Error::Unknown)?;
    Ok(())
}

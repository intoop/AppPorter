use crate::{
    prelude::*,
    transaction::tasks::{
        HandleList, Task, TaskList, impl_handle_category, impl_task_category, impl_task_list,
    },
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PhantomTask {
    PhantomData(PhantomData),
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct PhantomData;

#[async_trait]
impl Task for PhantomData {
    fn progress(&self) -> bool {
        todo!()
    }
    async fn get_rollback_task(&self) -> Result<TaskList> {
        todo!()
    }
    async fn prepare(&self) -> Result<HandleList> {
        todo!()
    }
}
impl_task_category!(PhantomTask { PhantomData });

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(untagged)]
#[specta(rename = "Task")]
pub(crate) enum TaskList {
    PhantomData(PhantomTask),
}
impl_task_list! {
    TaskList {
        PhantomData
    }
}

#[derive(Debug)]
pub(crate) enum PhantomTaskHandle {
    PhantomData(PhantomDataHandle),
}
impl_handle_category!(PhantomTaskHandle { PhantomData });

#[derive(Debug)]
pub(crate) struct PhantomDataHandle;

impl PhantomDataHandle {
    async fn commit(self) -> Result<()> {
        todo!()
    }
}

#[derive(Debug)]
pub(crate) enum HandleList {
    PhantomData(PhantomTaskHandle),
}

impl HandleList {
    pub(crate) async fn commit(self) -> Result<()> {
        match self {
            HandleList::PhantomData(handle) => handle.commit().await,
        }
    }
}

#[cfg(not(windows))]
pub(crate) mod other;
#[cfg(windows)]
pub(crate) mod windows;

use std::fmt::Debug;

pub(crate) use implementations::{HandleList, TaskList};
#[cfg(not(windows))]
pub(crate) use other as implementations;
#[cfg(windows)]
pub(crate) use windows as implementations;

use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy, Default)]
#[serde(rename_all = "snake_case")]
pub(crate) enum TaskDirection {
    #[default]
    Forward,
    Inverse,
}

#[async_trait]
pub(crate) trait Task: Send + Sync + Debug {
    fn progress(&self) -> bool;
    async fn get_rollback_task(&self) -> Result<TaskList>;
    async fn prepare(&self) -> Result<HandleList>;
}

macro_rules! impl_task_category {
    ($category:ty { $($variant:ident),+ $(,)? }) => {
        impl $category {
            pub(crate) fn progress(&self) -> bool {
                match self {
                    $(Self::$variant(task) => task.progress(),)+
                }
            }

            pub(crate) async fn get_rollback_task(
                &self,
            ) -> crate::prelude::Result<crate::transaction::tasks::TaskList>
            {
                match self {
                    $(Self::$variant(task) => task.get_rollback_task().await,)+
                }
            }

            pub(crate) async fn prepare(
                &self,
            ) -> crate::prelude::Result<crate::transaction::tasks::HandleList>
            {
                match self {
                    $(Self::$variant(task) => task.prepare().await,)+
                }
            }
        }
    }
}
use impl_task_category;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(transparent)]
pub(crate) struct ForwardTaskList(pub(crate) TaskList);

impl From<ForwardTaskList> for TaskList {
    fn from(value: ForwardTaskList) -> Self {
        value.0
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(transparent)]
pub(crate) struct InverseTaskList(pub(crate) TaskList);

impl From<InverseTaskList> for TaskList {
    fn from(value: InverseTaskList) -> Self {
        value.0
    }
}

macro_rules! impl_task_list {
    ($category_list:ident { $($variant:ident),+ $(,)? }) => {
        impl $category_list {
            pub(crate) fn progress(&self) -> bool {
                match self {
                    $(Self::$variant(category) => category.progress(),)+
                }
            }

            pub(crate) async fn get_rollback_task(
                &self,
            ) -> crate::prelude::Result<crate::transaction::tasks::TaskList>
            {
                match self {
                    $(Self::$variant(category) => category.get_rollback_task().await,)+
                }
            }

            pub(crate) async fn prepare(
                &self,
            ) -> crate::prelude::Result<crate::transaction::tasks::HandleList>
            {
                match self {
                    $(Self::$variant(category) => category.prepare().await,)+
                }
            }
        }
    };
}
use impl_task_list;

#[async_trait]
pub(crate) trait Handle: Send + Sync + Debug {
    async fn commit(self: Box<Self>) -> Result<()>;
}

#[async_trait]
pub(crate) trait HandleEnum: Send + Sync + Debug {
    async fn commit(self) -> Result<()>;
}

macro_rules! impl_handle_category {
    ($handle_enum:ident { $($variant:ident),+ $(,)? }) => {
        #[async_trait]
        impl crate::transaction::tasks::HandleEnum for $handle_enum {
            async fn commit(self) -> crate::prelude::Result<()> {
                match self {
                    $(Self::$variant(handle) => handle.commit().await,)+
                }
            }
        }
    };
}
use impl_handle_category;

macro_rules! impl_handle_list {
    ($handle_enum:ident { $($variant:ident),+ $(,)? }) => {
        #[async_trait]
        impl crate::transaction::tasks::HandleEnum for $handle_enum {
            async fn commit(self) -> crate::prelude::Result<()> {
                match self {
                    $(Self::$variant(handle) => handle.commit().await,)+
                }
            }
        }
    };
}
use impl_handle_list;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct NoopTask;

impl NoopTask {
    pub(crate) fn progress(&self) -> bool {
        false
    }

    pub(crate) async fn get_rollback_task(&self) -> Result<TaskList> {
        Ok(TaskList::Noop(NoopTask))
    }

    pub(crate) async fn prepare(&self) -> Result<HandleList> {
        Ok(HandleList::Noop(NoopHandle))
    }
}

#[async_trait]
impl Task for NoopTask {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<TaskList> {
        Ok(TaskList::Noop(NoopTask))
    }

    async fn prepare(&self) -> Result<HandleList> {
        Ok(HandleList::Noop(NoopHandle))
    }
}

#[derive(Debug)]
pub(crate) struct NoopHandle;

impl NoopHandle {
    pub(crate) async fn commit(self) -> Result<()> {
        Ok(())
    }
}

#[async_trait]
impl Handle for NoopHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        Ok(())
    }
}

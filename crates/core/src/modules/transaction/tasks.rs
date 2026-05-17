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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum TaskDirection {
    #[default]
    Forward,
    Inverse,
}

#[async_trait]
pub(crate) trait Task: Send + Sync + Debug {
    fn progress(&self) -> bool;
    async fn get_rollback_task(self) -> Result<TaskList>;
    async fn prepare(self) -> Result<HandleList>;
}

#[async_trait]
pub(crate) trait TaskEnum: Send + Sync + Debug {
    fn progress(&self) -> bool;
    async fn get_rollback_task(self) -> Result<TaskList>;
    async fn prepare(self) -> Result<HandleList>;
}

macro_rules! impl_task_category {
    ($category:ty { $($variant:ident),+ $(,)? }) => {
        #[async_trait]
        impl crate::transaction::tasks::TaskEnum for $category {
            fn progress(&self) -> bool {
                match self {
                    $(Self::$variant(task) => task.progress(),)+
                }
            }

            async fn get_rollback_task(
                self,
            ) -> crate::prelude::Result<crate::transaction::tasks::TaskList>
            {
                match self {
                    $(Self::$variant(task) => task.get_rollback_task().await,)+
                }
            }

            async fn prepare(
                self,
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

macro_rules! impl_task_list {
    ($category_list:ident { $($variant:ident),+ $(,)? }) => {
        use crate::transaction::tasks::Task as _;

        #[async_trait]
        impl crate::transaction::tasks::TaskEnum for $category_list {
            fn progress(&self) -> bool {
                match self {
                    $(Self::$variant(category) => category.progress(),)+
                }
            }

           async fn get_rollback_task(
                self,
            ) -> crate::prelude::Result<crate::transaction::tasks::TaskList>
            {
                match self {
                    $(Self::$variant(category) => category.get_rollback_task().await,)+
                }
            }

           async fn prepare(
                self,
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
        use crate::transaction::tasks::Handle as _;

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

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NoopTask;

#[async_trait]
impl Task for NoopTask {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Noop(NoopTask))
    }

    async fn prepare(self) -> Result<HandleList> {
        Ok(HandleList::Noop(Box::from(NoopHandle)))
    }
}

#[derive(Debug)]
pub(crate) struct NoopHandle;

#[async_trait]
impl Handle for NoopHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        Ok(())
    }
}

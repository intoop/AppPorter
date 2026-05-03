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

#[async_trait]
pub(crate) trait TaskEnum: Send + Sync + Debug {
    fn get_task(&self) -> &dyn Task;
    fn progress(&self) -> bool;
    async fn get_rollback_task(&self) -> Result<TaskList>;
    async fn prepare(&self) -> Result<HandleList>;
}

macro_rules! impl_task_category {
    ($category:ty { $($variant:ident),+ $(,)? }) => {
        #[async_trait]
        impl crate::transaction::tasks::TaskEnum for $category {
            fn get_task(&self) -> &dyn crate::transaction::tasks::Task {
                match self {
                    $(Self::$variant(task) => task,)+
                }
            }

            fn progress(&self) -> bool {
                self.get_task().progress()
            }

            async fn get_rollback_task(
                &self,
            ) -> crate::prelude::Result<crate::transaction::tasks::TaskList>
            {
                self.get_task().get_rollback_task().await
            }

            async fn prepare(
                &self,
            ) -> crate::prelude::Result<crate::transaction::tasks::HandleList>
            {
                self.get_task().prepare().await
            }
        }
    }
}
use impl_task_category;

macro_rules! impl_task_list {
    ($category_list:ident { $($variant:ident),+ $(,)? }) => {
        #[async_trait]
        impl crate::transaction::tasks::TaskEnum for $category_list {
            fn get_task(&self) -> &dyn crate::transaction::tasks::Task {
                match self {
                    $(Self::$variant(category) => category.get_task(),)+
                }
            }

            fn progress(&self) -> bool {
                self.get_task().progress()
            }

            async fn get_rollback_task(
                &self,
            ) -> crate::prelude::Result<crate::transaction::tasks::TaskList>
            {
                self.get_task().get_rollback_task().await
            }

            async fn prepare(
                &self,
            ) -> crate::prelude::Result<crate::transaction::tasks::HandleList>
            {
                self.get_task().prepare().await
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

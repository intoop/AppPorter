pub(crate) use implementations::{Handle, Task};
#[cfg(not(windows))]
pub(crate) use other as implementations;
#[cfg(windows)]
pub(crate) use windows as implementations;

#[cfg(not(windows))]
pub(crate) mod other;
#[cfg(windows)]
pub(crate) mod windows;

use crate::{operation::transaction::progress::TaskProgressWeight, prelude::*};
use std::fmt::Debug;

#[async_trait]
pub(crate) trait Kind: Send + Sync + Debug {
    fn progress_weight(&self) -> TaskProgressWeight;
    async fn get_rollback_task(self) -> Result<Task>;
    async fn prepare(self) -> Result<Handle>;
}

#[async_trait]
pub(crate) trait Enum: Send + Sync + Debug {
    fn progress_weight(&self) -> TaskProgressWeight;
    async fn get_rollback_task(self) -> Result<Task>;
    async fn prepare(self) -> Result<Handle>;
}

macro_rules! impl_enum {
    ($category_list:ident { $($variant:ident),+ $(,)? }) => {
        use crate::operation::task::Kind as _;

        #[async_trait]
        impl crate::operation::task::Enum for $category_list {
            fn progress_weight(&self) -> crate::operation::task::TaskProgressWeight {
                match self {
                    $(Self::$variant(category) => category.progress_weight(),)+
                }
            }

           #[tracing::instrument(skip(self), err)]
           async fn get_rollback_task(
                self,
            ) -> crate::prelude::Result<crate::operation::task::Task>
            {
                match self {
                    $(Self::$variant(category) => category.get_rollback_task().await,)+
                }
            }

           #[tracing::instrument(skip(self), err)]
           async fn prepare(
                self,
            ) -> crate::prelude::Result<crate::operation::task::Handle>
            {
                match self {
                    $(Self::$variant(category) => category.prepare().await,)+
                }
            }
        }
    };
}
use impl_enum;

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub(crate) struct NoopTask;

#[async_trait]
impl Kind for NoopTask {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.0,
            prepare: 0.0,
            execute: 0.0,
        }
    }

    async fn get_rollback_task(self) -> Result<Task> {
        Ok(Task::Noop(Self))
    }

    async fn prepare(self) -> Result<Handle> {
        Ok(Handle::Noop(Box::from(NoopHandle)))
    }
}

#[async_trait]
pub(crate) trait HandleKind: Send + Sync + Debug {
    async fn commit(self: Box<Self>) -> Result<()>;
}

#[async_trait]
pub(crate) trait HandleEnum: Send + Sync + Debug {
    async fn commit(self) -> Result<()>;
}

macro_rules! impl_handle_enum {
    ($handle_enum:ident { $($variant:ident),+ $(,)? }) => {
        use crate::operation::task::HandleKind as _;

        #[async_trait]
        impl crate::operation::task::HandleEnum for $handle_enum {
            #[tracing::instrument(skip(self), err)]
            async fn commit(self) -> crate::prelude::Result<()> {
                match self {
                    $(Self::$variant(handle) => handle.commit().await,)+
                }
            }
        }
    };
}
use impl_handle_enum;

#[derive(Debug)]
pub(crate) struct NoopHandle;

#[async_trait]
impl HandleKind for NoopHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        Ok(())
    }
}

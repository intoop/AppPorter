#[cfg(not(windows))]
pub(crate) mod other;
#[cfg(windows)]
pub(crate) mod windows;

use std::fmt::Debug;

use async_trait::async_trait;
pub(crate) use implementations::CategoryList;
#[cfg(not(windows))]
pub(crate) use other as implementations;
#[cfg(windows)]
pub(crate) use windows as implementations;

use crate::prelude::*;

pub(crate) trait Mode: Send + Sync + Debug {
    type Flip: Mode;
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
pub(crate) struct Forward;
impl Mode for Forward {
    type Flip = Inverse;
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
pub(crate) struct Inverse;
impl Mode for Inverse {
    type Flip = Forward;
}

#[async_trait]
pub(crate) trait Task: Send + Sync + Debug {
    fn progress(&self) -> bool;
    async fn get_rollback_task(&self) -> Result<Box<dyn Task>>;
    async fn prepare(&self) -> Result<Box<dyn Handle>>;
}

#[async_trait]
pub(crate) trait Handle: Send + Sync + Debug {
    async fn commit(self: Box<Self>) -> Result<()>;
}

macro_rules! impl_category {
    ($category:ident<M> { $($variant:ident),+ $(,)? }) => {
        impl_category!(@impl $category<crate::transaction::tasks::Forward> { $($variant),+ });
        impl_category!(@impl $category<crate::transaction::tasks::Inverse> { $($variant),+ });
    };
    (@impl $category:ty { $($variant:ident),+ $(,)? }) => {
        impl $category {
            pub(crate) fn get_task(&self) -> &dyn crate::transaction::tasks::Task {
                match self {
                    $(Self::$variant(task) => task,)+
                }
            }

            pub(crate) fn into_task(self) -> Box<dyn crate::transaction::tasks::Task> {
                match self {
                    $(Self::$variant(task) => Box::new(task),)+
                }
            }
        }

        #[async_trait]
        impl crate::transaction::tasks::Task for $category {
            fn progress(&self) -> bool {
                self.get_task().progress()
            }

            async fn get_rollback_task(
                &self,
            ) -> crate::prelude::Result<Box<dyn crate::transaction::tasks::Task>>
            {
                self.get_task().get_rollback_task().await
            }

            async fn prepare(
                &self,
            ) -> crate::prelude::Result<Box<dyn crate::transaction::tasks::Handle>>
            {
                self.get_task().prepare().await
            }
        }
    };
}
use impl_category;

macro_rules! impl_category_list {
    ($category_list:ident { $($variant:ident),+ $(,)? }) => {
        impl $category_list<crate::transaction::tasks::Forward> {
            pub(crate) fn get_task(&self) -> &dyn crate::transaction::tasks::Task {
                match self {
                    $(Self::$variant(category) => category.get_task(),)+
                }
            }

            pub(crate) fn into_task(self) -> Box<dyn crate::transaction::tasks::Task> {
                match self {
                    $(Self::$variant(category) => category.into_task(),)+
                }
            }
        }

        impl $category_list<crate::transaction::tasks::Inverse> {
            pub(crate) fn get_task(&self) -> &dyn crate::transaction::tasks::Task {
                match self {
                    $(Self::$variant(category) => category.get_task(),)+
                }
            }

            pub(crate) fn into_task(self) -> Box<dyn crate::transaction::tasks::Task> {
                match self {
                    $(Self::$variant(category) => category.into_task(),)+
                }
            }
        }
    };
}
use impl_category_list;

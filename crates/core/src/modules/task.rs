pub(crate) use implementations::{Handle, Task};
#[cfg(not(windows))]
pub(crate) use other as implementations;
#[cfg(windows)]
pub(crate) use windows as implementations;

#[cfg(not(windows))]
pub(crate) mod other;
#[cfg(windows)]
pub(crate) mod windows;

use crate::{prelude::*, transaction::progress::TaskProgressWeight};
use std::fmt::Debug;

pub(crate) trait Kind: Send + Sync + Debug {
    fn progress_weight(&self) -> TaskProgressWeight;
    fn get_rollback_task(self) -> Result<Option<Task>>;
    fn prepare(self) -> Result<Handle>;
}

pub(crate) trait Enum: Send + Sync + Debug {
    fn progress_weight(&self) -> TaskProgressWeight;
    fn get_rollback_task(self) -> Result<Option<Task>>;
    fn prepare(self) -> Result<Handle>;
}

macro_rules! impl_enum {
    ($category_list:ident { $($variant:ident),+ $(,)? }) => {
        use crate::task::Kind as _;


        impl crate::task::Enum for $category_list {
            fn progress_weight(&self) -> crate::task::TaskProgressWeight {
                match self {
                    $(Self::$variant(category) => category.progress_weight(),)+
                }
            }

           #[tracing::instrument(skip(self))]
           fn get_rollback_task(
                self,
            ) -> crate::prelude::Result<Option<crate::task::Task>>
            {
                match self {
                    $(Self::$variant(category) => category.get_rollback_task(),)+
                }
            }

           #[tracing::instrument(skip(self))]
           fn prepare(
                self,
            ) -> crate::prelude::Result<crate::task::Handle>
            {
                match self {
                    $(Self::$variant(category) => category.prepare(),)+
                }
            }
        }
    };
}
use impl_enum;

pub(crate) trait HandleKind: Send + Sync + Debug {
    fn commit(self: Box<Self>) -> Result<()>;
}

pub(crate) trait HandleEnum: Send + Sync + Debug {
    fn commit(self) -> Result<()>;
}

macro_rules! impl_handle_enum {
    ($handle_enum:ident { $($variant:ident),+ $(,)? }) => {
        use crate::task::HandleKind as _;


        impl crate::task::HandleEnum for $handle_enum {
            #[tracing::instrument(skip(self))]
            fn commit(self) -> crate::prelude::Result<()> {
                match self {
                    $(Self::$variant(handle) => handle.commit(),)+
                }
            }
        }
    };
}
use impl_handle_enum;

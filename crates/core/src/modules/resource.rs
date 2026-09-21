#[cfg(not(windows))]
pub(crate) use other as implementations;
#[cfg(windows)]
pub(crate) use windows as implementations;

#[cfg(not(windows))]
pub mod other;
#[cfg(windows)]
pub mod windows;

use crate::{prelude::*, task::Task};
use std::fmt::Debug;

pub(crate) trait Kind: Send + Sync + Debug {
    fn detect(self) -> Result<ExistingStates>;
    fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<Option<Task>>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Resource {
    pub(crate) ownership: Ownership,
    pub(crate) kind: implementations::List,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) enum Ownership {
    Full,
    External,
    Dependency,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) enum ExistingStates {
    Exact,
    Modified,
    Broken,
    Missing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) enum ExpectedStates {
    Exact,
    Functional,
    Exist,
    Deleted,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Scope {
    CurrentUser,
    AllUsers,
}

pub(crate) trait Enum: Send + Sync + Debug {
    fn detect(self) -> Result<ExistingStates>;
    fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<Option<Task>>;
}

macro_rules! impl_enum {
    ($category_list:ident { $($variant:ident),+ $(,)? }) => {
        use crate::resource::Kind as _;


        impl crate::resource::Enum for $category_list {
            #[tracing::instrument(skip(self))]
            fn detect(
                self,
            ) -> crate::prelude::Result<crate::resource::ExistingStates>
            {
                match self {
                    $(Self::$variant(category) => category.detect(),)+
                }
            }

            #[tracing::instrument(skip(self))]
            fn to_expected(
                 self,
                 existing_states: crate::resource::ExistingStates,
                 expected_states: crate::resource::ExpectedStates,
             ) -> crate::prelude::Result<Option<crate::task::Task>>
             {
                 match self {
                     $(Self::$variant(category) => category.to_expected(existing_states, expected_states),)+
                 }
             }
        }
    };
}
use impl_enum;

pub(crate) use implementations::ResourceList;
#[cfg(not(windows))]
pub(crate) use other as implementations;
#[cfg(windows)]
pub(crate) use windows as implementations;

#[cfg(not(windows))]
pub(crate) mod other;
#[cfg(windows)]
pub(crate) mod windows;

use crate::{operation::task::TaskList, prelude::*};
use std::fmt::Debug;

#[async_trait]
pub(crate) trait Kind: Send + Sync + Debug {
    async fn detect(self) -> Result<ExistingStates>;
    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<TaskList>;
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ExistingStates {
    Unchanged,
    Modified,
    Broken,
    Missing,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ExpectedStates {
    Exact,
    Functional,
    Exist,
    Deleted,
}

#[async_trait]
pub(crate) trait ResourceEnum: Send + Sync + Debug {
    async fn detect(self) -> Result<TaskList>;
}

macro_rules! impl_resource_enum {
    ($category_list:ident { $($variant:ident),+ $(,)? }) => {
        use crate::resource::Resource as _;

        impl crate::resource::ResourceEnum for $category_list {
           #[tracing::instrument(skip(self), err)]
           async fn detect(
                self,
            ) -> crate::prelude::Result<crate::resource::ResourceEnum>
            {
                match self {
                    $(Self::$variant(category) => category.detect().await,)+
                }
            }
        }
    };
}
use impl_resource_enum;

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Ownership {
    Full,
    External,
    Dependency,
}

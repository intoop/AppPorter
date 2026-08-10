pub(crate) use implementations::ResourceList;
#[cfg(not(windows))]
pub(crate) use other as implementations;
#[cfg(windows)]
pub(crate) use windows as implementations;

#[cfg(not(windows))]
pub(crate) mod other;
#[cfg(windows)]
pub(crate) mod windows;

#[async_trait]
pub(crate) trait Resource: Send + Sync + Debug {
    async fn detect(self) -> Result<TaskList>;
}

#[async_trait]
pub(crate) trait ResourceEnum: Send + Sync + Debug {
    async fn detect(self) -> Result<TaskList>;
}

macro_rules! impl_resource_enum {
    ($category_list:ident { $($variant:ident),+ $(,)? }) => {
        use crate::resource::Resource as _;

        #[async_trait]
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

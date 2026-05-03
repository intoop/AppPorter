use async_trait::async_trait;

use crate::{
    prelude::*,
    transaction::tasks::{Handle, Task, impl_category, impl_category_list},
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
    async fn get_rollback_task(&self) -> Result<Box<dyn Task>> {
        todo!()
    }
    async fn prepare(&self) -> Result<Box<dyn Handle>> {
        todo!()
    }
}
impl_category!(PhantomTask { PhantomData });

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(untagged)]
#[specta(rename = "Task")]
pub(crate) enum CategoryList {
    PhantomData(PhantomTask),
}
impl_category_list! {
    CategoryList {
        PhantomData
    }
}

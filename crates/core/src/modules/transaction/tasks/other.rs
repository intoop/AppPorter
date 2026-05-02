use async_trait::async_trait;

use crate::{
    prelude::*,
    transaction::tasks::{Forward, Handle, Inverse, Mode, Task, impl_category, impl_category_list},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PhantomData<M: Mode> {
    PhantomData(std::marker::PhantomData<M>),
}
#[async_trait]
impl Task for std::marker::PhantomData<Forward> {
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
#[async_trait]
impl Task for std::marker::PhantomData<Inverse> {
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
impl_category!(PhantomData<M> { PhantomData });

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(untagged)]
#[specta(rename = "Task")]
pub(crate) enum CategoryList<M: Mode> {
    PhantomData(PhantomData<M>),
}
impl_category_list! {
    CategoryList {
        PhantomData
    }
}

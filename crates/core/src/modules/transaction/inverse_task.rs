use async_trait::async_trait;

use super::task::{Forward, Inverse, Task, TaskCommit, TaskPrepare};
use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct InverseTask {
    pub task: Task,
}

impl InverseTask {
    #[must_use]
    pub fn new(task: Task) -> Self {
        Self { task }
    }
}

impl From<Task> for InverseTask {
    fn from(task: Task) -> Self {
        Self::new(task)
    }
}

#[async_trait]
impl TaskPrepare<Forward> for InverseTask {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit<Forward>>> {
        let inverse_commit: Box<dyn TaskCommit<Inverse>> = self.task.prepare().await?;
        Ok(Box::new(InverseTaskCommit(inverse_commit)))
    }
}

#[derive(Debug)]
struct InverseTaskCommit(Box<dyn TaskCommit<Inverse>>);

#[async_trait]
impl TaskCommit<Forward> for InverseTaskCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.0.commit().await
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for InverseTask {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit<Inverse>>> {
        let forward_commit: Box<dyn TaskCommit<Forward>> = self.task.prepare().await?;
        Ok(Box::new(InverseTaskInverseCommit(forward_commit)))
    }
}

#[derive(Debug)]
struct InverseTaskInverseCommit(Box<dyn TaskCommit<Forward>>);

#[async_trait]
impl TaskCommit<Inverse> for InverseTaskInverseCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.0.commit().await
    }
}

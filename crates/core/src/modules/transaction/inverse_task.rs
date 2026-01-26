use async_trait::async_trait;

use super::task::{Task, TaskCommit, TaskInverseCommit, TaskInversePrepare, TaskPrepare};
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
impl TaskPrepare for InverseTask {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit>> {
        let inverse_commit = self.task.prepare_inverse().await?;
        Ok(Box::new(InverseTaskCommit(inverse_commit)))
    }
}

#[derive(Debug)]
struct InverseTaskCommit(Box<dyn TaskInverseCommit>);

#[async_trait]
impl TaskCommit for InverseTaskCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.0.commit_inverse().await
    }
}

#[async_trait]
impl TaskInversePrepare for InverseTask {
    async fn prepare_inverse(&self) -> Result<Box<dyn TaskInverseCommit>> {
        let forward_commit = self.task.prepare().await?;
        Ok(Box::new(InverseTaskInverseCommit(forward_commit)))
    }
}

#[derive(Debug)]
struct InverseTaskInverseCommit(Box<dyn TaskCommit>);

#[async_trait]
impl TaskInverseCommit for InverseTaskInverseCommit {
    async fn commit_inverse(self: Box<Self>) -> Result<()> {
        self.0.commit().await
    }
}

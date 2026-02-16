pub mod helper;
pub mod progress;
pub mod task;

use task::{TaskCommit, TaskPrepare as _, TaskRollbackForward as _, TaskRollbackInverse as _};

use crate::{
    prelude::*,
    transaction::task::{ForwardHandle, InverseHandle, TaskEnum},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct Transaction {
    tasks: Vec<TaskEnum>,
    stage: Stage,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Preparing,
    Executing { last_finished_index: usize },
    Completed,
}

impl Transaction {
    pub fn new(tasks: Vec<TaskEnum>, progress_sender: OptionalSender<u32>) -> Result<Self> {
        progress::SENDER
            .set(progress_sender)
            .context("Failed to set progress sender")?;
        Ok(Transaction {
            tasks,
            stage: Stage::Preparing,
        })
    }

    pub async fn execute(&mut self) -> Result<()> {
        let task_count = self.tasks.len();
        let mut execute_handles: Vec<ExecuteHandle> = Vec::with_capacity(task_count);
        let mut rollback_handles: Vec<RollbackHandle> = Vec::with_capacity(task_count);

        for index in 0..task_count {
            match &self.tasks[index] {
                TaskEnum::Forward(task) => {
                    let rollback_task = task.get_rollback_task().await?;
                    let execute_handle = task.prepare().await?;
                    let rollback_handle = rollback_task.prepare().await?;
                    execute_handles.push(ExecuteHandle::Forward(execute_handle));
                    rollback_handles.push(RollbackHandle::Inverse(rollback_handle));
                }
                TaskEnum::Inverse(task) => {
                    let rollback_task = task.get_rollback_task().await?;
                    let execute_handle = task.prepare().await?;
                    let rollback_handle = rollback_task.prepare().await?;
                    execute_handles.push(ExecuteHandle::Inverse(execute_handle));
                    rollback_handles.push(RollbackHandle::Forward(rollback_handle));
                }
            };
        }

        for (index, handle) in execute_handles.into_iter().enumerate() {
            if let Err(e) = handle.commit().await {
                for i in (0..=index).rev() {
                    let _ = rollback_handles.remove(i).commit().await;
                }
                return Err(e);
            }
            self.stage = Stage::Executing {
                last_finished_index: index,
            };
        }

        self.stage = Stage::Completed;
        Ok(())
    }

    pub(crate) fn abort(self) {}
}

enum ExecuteHandle {
    Forward(ForwardHandle),
    Inverse(InverseHandle),
}

impl ExecuteHandle {
    async fn commit(self) -> Result<()> {
        match self {
            ExecuteHandle::Forward(h) => Box::new(h).commit().await,
            ExecuteHandle::Inverse(h) => Box::new(h).commit().await,
        }
    }
}

enum RollbackHandle {
    Forward(ForwardHandle),
    Inverse(InverseHandle),
}

impl RollbackHandle {
    async fn commit(self) -> Result<()> {
        match self {
            RollbackHandle::Forward(h) => Box::new(h).commit().await,
            RollbackHandle::Inverse(h) => Box::new(h).commit().await,
        }
    }
}

impl Drop for Transaction {
    fn drop(&mut self) {
        if let Stage::Preparing = self.stage {}
    }
}

pub mod helper;
pub mod inverse_task;
pub mod progress;
pub mod task;

use inverse_task::InverseTask;
use task::{Forward, Inverse, Task, TaskCommit, TaskPrepare as _};

use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum TaskOrInverse {
    Task(Task),
    Inverse(InverseTask),
}

impl From<Task> for TaskOrInverse {
    fn from(task: Task) -> Self {
        TaskOrInverse::Task(task)
    }
}

impl From<InverseTask> for TaskOrInverse {
    fn from(inverse: InverseTask) -> Self {
        TaskOrInverse::Inverse(inverse)
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct Transaction {
    tasks: Vec<TaskOrInverse>,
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
    pub fn new(tasks: Vec<TaskOrInverse>, progress_sender: OptionalSender<u32>) -> Result<Self> {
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
        let mut forward_handles: Vec<Box<dyn TaskCommit<Forward>>> = Vec::with_capacity(task_count);
        let mut inverse_handles: Vec<Box<dyn TaskCommit<Inverse>>> = Vec::with_capacity(task_count);

        for index in 0..task_count {
            let (forward, inverse) = match &self.tasks[index] {
                TaskOrInverse::Task(task) => {
                    let forward: Box<dyn TaskCommit<Forward>> = task.prepare().await?;
                    let inverse: Box<dyn TaskCommit<Inverse>> = task.prepare().await?;
                    (forward, inverse)
                }
                TaskOrInverse::Inverse(inverse_task) => {
                    let forward: Box<dyn TaskCommit<Forward>> = inverse_task.prepare().await?;
                    let inverse: Box<dyn TaskCommit<Inverse>> = inverse_task.prepare().await?;
                    (forward, inverse)
                }
            };
            inverse_handles.push(inverse);
            forward_handles.push(forward);
        }

        for (index, handle) in forward_handles.into_iter().enumerate() {
            if let Err(e) = handle.commit().await {
                for i in (0..=index).rev() {
                    let _ = inverse_handles.remove(i).commit().await;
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

impl Drop for Transaction {
    fn drop(&mut self) {
        if let Stage::Preparing = self.stage {}
    }
}

pub mod helper;
mod progress;
pub mod task;

pub use helper::*;
pub use task::*;

use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct Transaction {
    tasks: Vec<Task>,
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
    pub fn new(tasks: Vec<Task>, progress_sender: OptionalSender<u32>) -> Result<Self> {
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
        let mut forward_handles = Vec::with_capacity(task_count);
        let mut inverse_handles = Vec::with_capacity(task_count);

        for index in 0..task_count {
            inverse_handles.push(self.tasks[index].prepare_inverse().await?);
            forward_handles.push(self.prepare_task(index).await?);
        }

        for (index, handle) in forward_handles.into_iter().enumerate() {
            if let Err(e) = handle.commit().await {
                for i in (0..=index).rev() {
                    let _ = inverse_handles.remove(i).commit_inverse().await;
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

    #[allow(clippy::unused_self)]
    pub(crate) fn abort(self) {}
}

impl Drop for Transaction {
    fn drop(&mut self) {
        if let Stage::Preparing = self.stage {}
    }
}

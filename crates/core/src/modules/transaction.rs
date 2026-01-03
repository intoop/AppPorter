mod error;
mod progress;
mod task;

pub(crate) use error::*;
pub(crate) use task::*;

use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct Transaction {
    tasks: Vec<Task>,
    stage: Stage,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Stage {
    Preparing,
    Executing { last_finished_index: usize },
    Completed,
}

impl Transaction {
    pub(crate) async fn new(
        tasks: Vec<Task>,
        progress_sender: OptionalSender<u32>,
    ) -> TransactionResult<Self> {
        progress::SENDER.set(progress_sender)?;
        Ok(Transaction {
            tasks,
            stage: Stage::Preparing,
        })
    }

    pub(crate) async fn execute(&mut self) -> TransactionResult<()> {
        let task_count = self.tasks.len();
        for index in 0..task_count {
            self.execute_task(index).await?;
            self.stage = Stage::Executing {
                last_finished_index: index,
            };
        }
        Ok(())
    }

    pub(crate) async fn abort(self) {}
}

impl Drop for Transaction {
    fn drop(&mut self) {
        if let Stage::Preparing = self.stage {}
    }
}

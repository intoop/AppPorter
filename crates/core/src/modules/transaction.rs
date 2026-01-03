mod error;
mod progress;
mod registry;
mod task;

pub(crate) use error::*;
pub(crate) use task::*;

use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct Transaction {
    operation: Operation,
    tasks: Vec<Task>,
    stage: Stage,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Operation {
    Install,
    Uninstall,
    Update,
    Modify,
    Reintegrate,
    Repair,
    Custom(String),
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
        operation_type: Operation,
        progress_sender: OptionalSender<u32>,
    ) -> TransactionResult<Self> {
        progress::SENDER.set(progress_sender)?;
        Ok(Transaction {
            operation: operation_type,
            tasks: Vec::new(),
            stage: Stage::Preparing,
        })
    }

    pub(crate) fn add_task(&mut self, task: Task) {
        self.tasks.push(task);
    }

    pub(crate) async fn abort(self) {}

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
}

impl Drop for Transaction {
    fn drop(&mut self) {
        if let Stage::Preparing = self.stage {}
    }
}

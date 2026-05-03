pub(crate) mod progress;
pub(crate) mod tasks;

pub(crate) use inner::Transaction;
mod inner {
    use crate::{
        prelude::*,
        transaction::{
            progress,
            tasks::{HandleEnum as _, HandleList, TaskEnum as _, TaskList},
        },
    };

    #[derive(Debug)]
    pub(crate) struct Transaction {
        tasks: Vec<TaskList>,
        stage: Stage,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
    #[serde(rename_all = "snake_case")]
    pub(crate) enum Stage {
        Preparing,
        Executing { last_finished_index: usize },
        Completed,
    }

    impl Transaction {
        pub(crate) fn new(
            tasks: Vec<TaskList>,
            progress_sender: OptionalSender<(String, f32)>,
        ) -> Result<Self> {
            progress::SENDER
                .set_sender(progress_sender)
                .context("Failed to set progress sender")?;
            Ok(Transaction {
                tasks,
                stage: Stage::Preparing,
            })
        }

        pub(crate) async fn execute(&mut self) -> Result<()> {
            let task_count = self.tasks.len();
            let mut rollback_tasks: Vec<TaskList> = Vec::with_capacity(task_count);
            let mut handles: Vec<HandleList> = Vec::with_capacity(task_count);

            for (index, task) in self.tasks.iter().enumerate() {
                progress::SENDER.set_index(index);
                rollback_tasks.push(task.get_rollback_task().await?);
            }

            for (index, task) in self.tasks.iter().enumerate() {
                progress::SENDER.set_index(index);
                handles.push(task.prepare().await?);
            }

            for (index, handle) in handles.into_iter().enumerate() {
                if let Err(e) = handle.commit().await {
                    let mut rollback_handles: Vec<HandleList> = Vec::with_capacity(index + 1);
                    for i in (0..=index).rev() {
                        let rollback_handle = rollback_tasks.remove(i).prepare().await?;
                        rollback_handles.push(rollback_handle);
                    }
                    for handle in rollback_handles {
                        handle.commit().await?;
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
    }

    impl Drop for Transaction {
        fn drop(&mut self) {
            if let Stage::Preparing = self.stage {}
        }
    }
}

pub(crate) mod progress;
pub(crate) mod tasks;

pub(crate) use inner::PlannedTransaction;
mod inner {
    use crate::{
        prelude::*,
        transaction::{
            progress,
            tasks::{HandleEnum as _, HandleList, TaskEnum as _, TaskList},
        },
    };

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    pub(crate) struct PlannedTransaction {
        tasks: Vec<TaskList>,
    }

    #[derive(Debug)]
    pub(crate) struct PreparedTransaction {
        tasks: Vec<TaskList>,
        handles: Vec<HandleList>,
        rollback_tasks: Vec<TaskList>,
        last_finished_index: Option<usize>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    pub(crate) struct ExecutedTransaction {
        tasks: Vec<TaskList>,
        rollback_tasks: Vec<TaskList>,
    }

    impl PlannedTransaction {
        pub(crate) fn new(
            tasks: Vec<TaskList>,
            progress_sender: OptionalSender<(String, f32)>,
        ) -> Result<Self> {
            progress::SENDER
                .set_sender(progress_sender)
                .context("Failed to set progress sender")?;
            Ok(Self { tasks })
        }

        pub(crate) async fn prepare(self) -> Result<PreparedTransaction> {
            let task_count = self.tasks.len();

            let mut rollback_tasks = Vec::with_capacity(task_count);
            let mut handles = Vec::with_capacity(task_count);

            for (index, task) in self.tasks.iter().enumerate() {
                progress::SENDER.set_index(index);
                rollback_tasks.push(task.get_rollback_task().await?);
            }

            for (index, task) in self.tasks.iter().enumerate() {
                progress::SENDER.set_index(index);
                handles.push(task.prepare().await?);
            }

            Ok(PreparedTransaction {
                tasks: self.tasks,
                handles,
                rollback_tasks,
                last_finished_index: None,
            })
        }
    }

    impl PreparedTransaction {
        pub(crate) async fn execute(mut self) -> Result<ExecutedTransaction> {
            let handles = std::mem::take(&mut self.handles);

            for (index, handle) in handles.into_iter().enumerate() {
                progress::SENDER.set_index(index);
                if let Err(commit_error) = handle.commit().await {
                    self.last_finished_index = Some(index);
                    self.abort().await?;
                    return Err(commit_error);
                }
                self.last_finished_index = Some(index);
            }

            Ok(ExecutedTransaction {
                tasks: self.tasks,
                rollback_tasks: self.rollback_tasks,
            })
        }

        async fn abort(mut self) -> Result<ExecutedTransaction> {
            let Some(last_finished_index) = self.last_finished_index else {
                return Ok(ExecutedTransaction {
                    tasks: self.tasks,
                    rollback_tasks: self.rollback_tasks,
                });
            };

            let mut rollback_handles: Vec<HandleList> = Vec::with_capacity(last_finished_index + 1);
            for i in (0..=last_finished_index).rev() {
                let rollback_handle = self.rollback_tasks.remove(i).prepare().await?;
                rollback_handles.push(rollback_handle);
            }
            for handle in rollback_handles {
                handle.commit().await?;
            }

            Ok(ExecutedTransaction {
                tasks: self.tasks,
                rollback_tasks: self.rollback_tasks,
            })
        }
    }
}

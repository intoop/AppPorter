pub(crate) mod helper;
pub(crate) mod progress;
pub(crate) mod tasks;

pub(crate) use inner::Transaction;
mod inner {
    use crate::{
        prelude::*,
        transaction::{
            progress,
            tasks::{HandleEnum, TaskEnum},
        },
    };

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    pub(crate) struct Transaction {
        tasks: Vec<TaskEnum>,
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
            tasks: Vec<TaskEnum>,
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
            let mut rollback_tasks: Vec<TaskEnum> = Vec::with_capacity(task_count);
            let mut handles: Vec<HandleEnum> = Vec::with_capacity(task_count);

            let mut total_progress = 0.0;
            for (index, task) in self.tasks.iter().enumerate() {
                let is_progress = match task {
                    TaskEnum::Forward(task) => task.clone().resolve().progress(),
                    TaskEnum::Inverse(task) => task.clone().resolve().progress(),
                };
                if is_progress {
                    total_progress += 100.0;
                } else {
                    total_progress += 1.0;
                }
            }

            for (index, task) in self.tasks.iter().enumerate() {
                match task {
                    TaskEnum::Forward(task) => {
                        progress::SENDER.set_index(index);
                        let rollback_task = task.clone().resolve().get_rollback_task().await?;
                        rollback_tasks.push(TaskEnum::Inverse(rollback_task));
                        let execute_handle = task.clone().resolve().prepare().await?;
                        handles.push(HandleEnum::Forward(execute_handle));
                    }
                    TaskEnum::Inverse(task) => {
                        progress::SENDER.set_index(index);
                        let rollback_task = task.clone().resolve().get_rollback_task().await?;
                        rollback_tasks.push(TaskEnum::Forward(rollback_task));
                        let execute_handle = task.clone().resolve().prepare().await?;
                        handles.push(HandleEnum::Inverse(execute_handle));
                    }
                }
            }

            for (index, handle) in handles.into_iter().enumerate() {
                if let Err(e) = handle.commit().await {
                    let mut rollback_handles = Vec::with_capacity(index + 1);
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

pub(crate) mod progress;
pub(crate) mod tasks;

pub(crate) use inner::PlannedTransaction;
mod inner {
    use crate::{
        prelude::*,
        transaction::{
            progress::{self, PROGRESS, StageProgress, TaskProgress, TotalProgress, UnitProgress},
            tasks::{HandleEnum as _, HandleList, TaskEnum as _, TaskList},
        },
    };

    #[derive(Debug)]
    pub(crate) struct PlannedTransaction {
        tasks: Vec<TaskList>,
    }

    #[derive(Debug)]
    pub(crate) struct PreparedTransaction {
        handles: Vec<PreparedHandle>,
        rollback_tasks: Vec<TaskList>,
        last_finished_index: Option<usize>,
    }

    #[derive(Debug)]
    pub(crate) struct PreparedHandle {
        handle: HandleList,
        execute_weight: f64,
    }

    impl PlannedTransaction {
        pub(crate) fn new(
            tasks: Vec<TaskList>,
            tx_total_progress: OptionalSender<TotalProgress>,
            tx_stage_progress: OptionalSender<StageProgress>,
            tx_task_progress: OptionalSender<TaskProgress>,
        ) -> Self {
            let _ = PROGRESS.set_sender(tx_total_progress, tx_stage_progress, tx_task_progress);
            Self { tasks }
        }

        pub(crate) async fn prepare(self) -> Result<PreparedTransaction> {
            let task_count = self.tasks.len();

            let mut rollback_tasks = Vec::with_capacity(task_count);
            let mut handles = Vec::with_capacity(task_count);

            let mut total_get_rollback_task = 0.0;
            let mut total_prepare = 0.0;
            let mut total_execute = 0.0;
            for task in &self.tasks {
                let progress_weight = task.progress_weight();

                total_get_rollback_task += progress_weight.get_rollback_task * 100.0;
                total_prepare += progress_weight.prepare * 100.0;
                total_execute += progress_weight.execute * 100.0;
            }
            let _ = PROGRESS.set_total(total_get_rollback_task, total_prepare, total_execute);

            let _ = PROGRESS.set_stage(progress::Stage::GettingRollbackTask(UnitProgress {
                current: 0.0,
                index: 0,
            }));
            for (index, task) in self.tasks.clone().into_iter().enumerate() {
                let _ = PROGRESS
                    .set_index(index, 0.0, task.progress_weight().get_rollback_task)
                    .await;
                rollback_tasks.push(task.clone().get_rollback_task().await?);
                let _ = PROGRESS
                    .set_index(index, 100.0, task.progress_weight().get_rollback_task)
                    .await;
            }

            let _ = PROGRESS.set_stage(progress::Stage::Preparing(UnitProgress {
                current: 0.0,
                index: 0,
            }));
            for (index, task) in self.tasks.into_iter().enumerate() {
                let progress_weight = task.progress_weight();
                let _ = PROGRESS
                    .set_index(index, 0.0, progress_weight.prepare)
                    .await;
                handles.push(PreparedHandle {
                    handle: task.prepare().await?,
                    execute_weight: progress_weight.execute,
                });
                let _ = PROGRESS
                    .set_index(index, 100.0, progress_weight.prepare)
                    .await;
            }

            Ok(PreparedTransaction {
                handles,
                rollback_tasks,
                last_finished_index: None,
            })
        }
    }

    impl PreparedTransaction {
        pub(crate) async fn execute(mut self) -> Result<()> {
            let handles = std::mem::take(&mut self.handles);

            let _ = PROGRESS.set_stage(progress::Stage::Executing(UnitProgress {
                current: 0.0,
                index: 0,
            }));
            for (index, prepared_handle) in handles.into_iter().enumerate() {
                let _ = PROGRESS
                    .set_index(index, 0.0, prepared_handle.execute_weight)
                    .await;
                if let Err(commit_error) = prepared_handle.handle.commit().await {
                    self.last_finished_index = Some(index);
                    self.abort().await?;
                    return Err(commit_error);
                }
                self.last_finished_index = Some(index);
                let _ = PROGRESS
                    .set_index(index, 100.0, prepared_handle.execute_weight)
                    .await;
            }

            Ok(())
        }

        async fn abort(mut self) -> Result<()> {
            let Some(last_finished_index) = self.last_finished_index else {
                return Ok(());
            };

            let mut rollback_handles: Vec<HandleList> = Vec::with_capacity(last_finished_index + 1);
            for i in (0..=last_finished_index).rev() {
                let rollback_handle = self.rollback_tasks.remove(i).prepare().await?;
                rollback_handles.push(rollback_handle);
            }
            for handle in rollback_handles {
                handle.commit().await?;
            }

            Ok(())
        }
    }
}

pub(crate) mod progress;

use crate::{
    prelude::*,
    task::{Enum as _, Handle, HandleEnum as _, Task},
    transaction::progress::{PROGRESS, StageProgress, TaskProgress, TotalProgress, UnitProgress},
};

#[derive(Debug)]
pub(crate) struct PlannedTransaction {
    tasks: Vec<Task>,
}

#[derive(Debug)]
pub(crate) struct PreparedTransaction {
    handles: Vec<PreparedHandle>,
    rollback_tasks: Vec<Task>,
    last_finished_index: Option<usize>,
}

#[derive(Debug)]
pub(crate) struct PreparedHandle {
    handle: Handle,
    execute_weight: f64,
}

impl PlannedTransaction {
    pub(crate) fn new(
        tasks: Vec<Task>,
        on_total_progress: impl Fn(TotalProgress) + Send + Sync + 'static,
        on_stage_progress: impl Fn(StageProgress) + Send + Sync + 'static,
        on_task_progress: impl Fn(TaskProgress) + Send + Sync + 'static,
    ) -> Self {
        PROGRESS.set_reporter(
            Box::new(on_total_progress),
            Box::new(on_stage_progress),
            Box::new(on_task_progress),
        );
        Self { tasks }
    }

    #[tracing::instrument(skip(self))]
    pub(crate) fn prepare(self) -> Result<PreparedTransaction> {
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
        PROGRESS.set_total(total_get_rollback_task, total_prepare, total_execute);

        PROGRESS.set_stage(progress::Stage::GettingRollbackTask(UnitProgress {
            current: 0.0,
            index: 0,
        }));
        for (index, task) in self.tasks.clone().into_iter().enumerate() {
            PROGRESS.set_index(index, 0.0, task.progress_weight().get_rollback_task);
            if let Some(task) = task.clone().get_rollback_task()? {
                rollback_tasks.push(task);
            }
            PROGRESS.set_index(index, 100.0, task.progress_weight().get_rollback_task);
        }

        PROGRESS.set_stage(progress::Stage::Preparing(UnitProgress {
            current: 0.0,
            index: 0,
        }));
        for (index, task) in self.tasks.into_iter().enumerate() {
            let progress_weight = task.progress_weight();
            PROGRESS.set_index(index, 0.0, progress_weight.prepare);
            handles.push(PreparedHandle {
                handle: task.prepare()?,
                execute_weight: progress_weight.execute,
            });
            PROGRESS.set_index(index, 100.0, progress_weight.prepare);
        }

        Ok(PreparedTransaction {
            handles,
            rollback_tasks,
            last_finished_index: None,
        })
    }
}

impl PreparedTransaction {
    #[tracing::instrument(skip(self))]
    pub(crate) fn execute(mut self) -> Result<()> {
        let handles = std::mem::take(&mut self.handles);

        PROGRESS.set_stage(progress::Stage::Executing(UnitProgress {
            current: 0.0,
            index: 0,
        }));
        for (index, prepared_handle) in handles.into_iter().enumerate() {
            PROGRESS.set_index(index, 0.0, prepared_handle.execute_weight);
            if let Err(commit_error) = prepared_handle.handle.commit() {
                self.last_finished_index = Some(index);
                self.abort()?;
                return Err(commit_error);
            }
            self.last_finished_index = Some(index);
            PROGRESS.set_index(index, 100.0, prepared_handle.execute_weight);
        }

        Ok(())
    }

    #[tracing::instrument(skip(self))]
    fn abort(mut self) -> Result<()> {
        let Some(last_finished_index) = self.last_finished_index else {
            return Ok(());
        };

        let mut rollback_handles: Vec<Handle> = Vec::with_capacity(last_finished_index + 1);
        for i in (0..=last_finished_index).rev() {
            let rollback_handle = self.rollback_tasks.remove(i).prepare()?;
            rollback_handles.push(rollback_handle);
        }
        for handle in rollback_handles {
            handle.commit()?;
        }

        Ok(())
    }
}

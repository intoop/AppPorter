use std::sync::RwLock;

use crate::prelude::*;

pub(crate) struct TransactionProgress {
    pub(crate) sender_total_progress: RwLock<OptionalSender<TotalProgress>>,
    pub(crate) sender_stage_progress: RwLock<OptionalSender<StageProgress>>,
    pub(crate) sender_task_progress: RwLock<OptionalSender<TaskProgress>>,
    pub(crate) state: RwLock<ProgressState>,
}

pub(super) static PROGRESS: TransactionProgress = TransactionProgress {
    sender_total_progress: RwLock::new(OptionalSender(None)),
    sender_stage_progress: RwLock::new(OptionalSender(None)),
    sender_task_progress: RwLock::new(OptionalSender(None)),
    state: RwLock::new(ProgressState(Status::Running(StageUnitProgress {
        stage: Stage::GettingRollbackTask(UnitProgress {
            current: 0.0,
            index: 0,
        }),
        get_rollback_task: 0.0,
        prepare: 0.0,
        execute: 0.0,
    }))),
};

impl TransactionProgress {
    pub(super) fn set_sender(
        &self,
        tx_total_progress: OptionalSender<TotalProgress>,
        tx_stage_progress: OptionalSender<StageProgress>,
        tx_task_progress: OptionalSender<TaskProgress>,
    ) -> Result<()> {
        let mut sender_total_progress_guard = self
            .sender_total_progress
            .write()
            .map_err(|_| anyhow!("Failed to set progress sender"))?;
        *sender_total_progress_guard = tx_total_progress;

        let mut sender_stage_progress_guard = self
            .sender_stage_progress
            .write()
            .map_err(|_| anyhow!("Failed to set progress sender"))?;
        *sender_stage_progress_guard = tx_stage_progress;

        let mut sender_task_progress_guard = self
            .sender_task_progress
            .write()
            .map_err(|_| anyhow!("Failed to set progress sender"))?;
        *sender_task_progress_guard = tx_task_progress;

        Ok(())
    }

    pub(super) fn set_total(
        &self,
        total_get_rollback_task: f64,
        total_prepare: f64,
        total_execute: f64,
    ) -> Result<()> {
        let binding = &mut self
            .state
            .write()
            .map_err(|_| anyhow!("Failed to set progress sender"))?;
        let progress_state = match &mut binding.0 {
            Status::Running(progress_state) | Status::RollingBack(progress_state) => progress_state,
        };
        progress_state.get_rollback_task = total_get_rollback_task;
        progress_state.prepare = total_prepare;
        progress_state.execute = total_execute;

        Ok(())
    }

    pub(super) fn set_stage(&self, stage: Stage<UnitProgress>) -> Result<()> {
        match &mut self
            .state
            .write()
            .map_err(|_| anyhow!("Failed to set progress sender"))?
            .0
        {
            Status::Running(progress_state) | Status::RollingBack(progress_state) => {
                progress_state.stage = stage;
            }
        }

        Ok(())
    }

    pub(super) async fn set_index(&self, index: usize, progress: f64, weight: f64) -> Result<()> {
        let index_progress = IndexProgress { index, progress };
        let task_progress = {
            let mut binding = self
                .state
                .write()
                .map_err(|_| anyhow!("Failed to set progress state"))?;
            let progress_state = match &mut binding.0 {
                Status::Running(progress_state) | Status::RollingBack(progress_state) => {
                    progress_state
                }
            };

            match &mut progress_state.stage {
                Stage::GettingRollbackTask(UnitProgress {
                    current,
                    index: current_index,
                })
                | Stage::Preparing(UnitProgress {
                    current,
                    index: current_index,
                })
                | Stage::Executing(UnitProgress {
                    current,
                    index: current_index,
                }) => {
                    *current += progress * weight;
                    *current_index = index;
                }
            }

            match binding.0 {
                Status::Running(progress_state) => Status::Running(match progress_state.stage {
                    Stage::GettingRollbackTask(_) => Stage::GettingRollbackTask(index_progress),
                    Stage::Preparing(_) => Stage::Preparing(index_progress),
                    Stage::Executing(_) => Stage::Executing(index_progress),
                }),
                Status::RollingBack(progress_state) => {
                    Status::RollingBack(match progress_state.stage {
                        Stage::GettingRollbackTask(_) => Stage::GettingRollbackTask(index_progress),
                        Stage::Preparing(_) => Stage::Preparing(index_progress),
                        Stage::Executing(_) => Stage::Executing(index_progress),
                    })
                }
            }
        };

        self.sender_task_progress
            .read()
            .map_or_else(|_| None.into(), |guard| guard.clone())
            .send(task_progress)
            .await?;

        let _ = self.send_progress().await;

        Ok(())
    }

    pub(super) fn get_sender(&'static self) -> Result<OptionalSender<f64>> {
        let sender_task_progress = self
            .sender_task_progress
            .read()
            .map_or_else(|_| None.into(), |guard| guard.clone());

        let status = self
            .state
            .read()
            .map_err(|_| anyhow!("Failed to get progress state"))?
            .0;

        let (tx, mut rx) = tokio::sync::mpsc::channel::<f64>(100);

        tokio::spawn(async move {
            while let Some(progress) = rx.recv().await {
                let task_progress = match status {
                    Status::Running(progress_state) => {
                        Status::Running(match progress_state.stage {
                            Stage::GettingRollbackTask(UnitProgress { current: _, index }) => {
                                Stage::GettingRollbackTask(IndexProgress { index, progress })
                            }
                            Stage::Preparing(UnitProgress { current: _, index }) => {
                                Stage::Preparing(IndexProgress { index, progress })
                            }
                            Stage::Executing(UnitProgress { current: _, index }) => {
                                Stage::Executing(IndexProgress { index, progress })
                            }
                        })
                    }
                    Status::RollingBack(progress_state) => {
                        Status::RollingBack(match progress_state.stage {
                            Stage::GettingRollbackTask(UnitProgress { current: _, index }) => {
                                Stage::GettingRollbackTask(IndexProgress { index, progress })
                            }
                            Stage::Preparing(UnitProgress { current: _, index }) => {
                                Stage::Preparing(IndexProgress { index, progress })
                            }
                            Stage::Executing(UnitProgress { current: _, index }) => {
                                Stage::Executing(IndexProgress { index, progress })
                            }
                        })
                    }
                };

                let _ = sender_task_progress.send(task_progress).await;
                let _ = self.send_progress().await;
            }
        });

        Ok(OptionalSender(Some(tx)))
    }

    async fn send_progress(&self) -> Result<()> {
        let (total_progress, stage_progress) = {
            let binding = self
                .state
                .read()
                .map_err(|_| anyhow!("Failed to get progress state"))?;

            let progress_state = match &binding.0 {
                Status::Running(progress_state) | Status::RollingBack(progress_state) => {
                    progress_state
                }
            };

            let total =
                progress_state.get_rollback_task + progress_state.prepare + progress_state.execute;

            match progress_state.stage {
                Stage::GettingRollbackTask(UnitProgress { current, index: _ }) => (
                    Status::Running(
                        (current + progress_state.prepare + progress_state.execute) / total,
                    ),
                    Status::Running(Stage::GettingRollbackTask(
                        current / progress_state.get_rollback_task,
                    )),
                ),
                Stage::Preparing(UnitProgress { current, index: _ }) => (
                    Status::Running(
                        (progress_state.get_rollback_task + current + progress_state.execute)
                            / total,
                    ),
                    Status::Running(Stage::Preparing(current / progress_state.prepare)),
                ),
                Stage::Executing(UnitProgress { current, index: _ }) => (
                    Status::Running(
                        (progress_state.get_rollback_task + progress_state.prepare + current)
                            / total,
                    ),
                    Status::Running(Stage::Executing(current / progress_state.execute)),
                ),
            }
        };

        let sender_total_progress = self
            .sender_total_progress
            .read()
            .map_or_else(|_| None.into(), |guard| guard.clone());

        let sender_stage_progress = self
            .sender_stage_progress
            .read()
            .map_or_else(|_| None.into(), |guard| guard.clone());

        sender_total_progress.send(total_progress).await?;
        sender_stage_progress.send(stage_progress).await?;

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProgressState(Status<StageUnitProgress>);

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StageUnitProgress {
    pub(crate) stage: Stage<UnitProgress>,

    pub(crate) get_rollback_task: f64,
    pub(crate) prepare: f64,
    pub(crate) execute: f64,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UnitProgress {
    pub(crate) current: f64,
    pub(crate) index: usize,
}

pub(crate) type TotalProgress = Status<f64>;

pub(crate) type StageProgress = Status<Stage<f64>>;

pub(crate) type TaskProgress = Status<Stage<IndexProgress>>;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexProgress {
    pub(crate) index: usize,
    pub(crate) progress: f64,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status<T> {
    Running(T),
    RollingBack(T),
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage<T> {
    GettingRollbackTask(T),
    Preparing(T),
    Executing(T),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TaskProgressWeight {
    pub(crate) get_rollback_task: f64,
    pub(crate) prepare: f64,
    pub(crate) execute: f64,
}

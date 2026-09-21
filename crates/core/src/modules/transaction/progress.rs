use std::sync::RwLock;

pub(crate) struct TransactionProgress {
    reporter: RwLock<ProgressReporter>,
    state: RwLock<ProgressState>,
}

pub(crate) static PROGRESS: TransactionProgress = TransactionProgress {
    reporter: RwLock::new(ProgressReporter::Uninitialized),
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
    pub(crate) fn set_reporter(
        &self,
        on_total_progress: Box<dyn Fn(TotalProgress) + Send + Sync>,
        on_stage_progress: Box<dyn Fn(StageProgress) + Send + Sync>,
        on_task_progress: Box<dyn Fn(TaskProgress) + Send + Sync>,
    ) {
        if let Ok(mut reporter) = self.reporter.write() {
            *reporter = ProgressReporter::Ready(ProgressCallbacks {
                total: on_total_progress,
                stage: on_stage_progress,
                task: on_task_progress,
            });
        }
    }

    pub(crate) fn set_total(
        &self,
        total_get_rollback_task: f64,
        total_prepare: f64,
        total_execute: f64,
    ) {
        let Ok(binding) = &mut self.state.write() else {
            return;
        };
        let (Status::Running(progress_state) | Status::RollingBack(progress_state)) =
            &mut binding.0
        else {
            return;
        };
        progress_state.get_rollback_task = total_get_rollback_task;
        progress_state.prepare = total_prepare;
        progress_state.execute = total_execute;
    }

    pub(crate) fn set_stage(&self, stage: Stage<UnitProgress>) {
        let Ok(mut progress_state) = self.state.write() else {
            return;
        };

        match &mut progress_state.0 {
            Status::Running(progress_state) | Status::RollingBack(progress_state) => {
                progress_state.stage = stage;
            }
            Status::Uninitialized => (),
        }
    }

    pub(crate) fn set_index(&self, index: usize, progress: f64, weight: f64) {
        let index_progress = IndexProgress { index, progress };
        let task_progress = {
            let Ok(mut binding) = self.state.write() else {
                return;
            };
            let (Status::Running(progress_state) | Status::RollingBack(progress_state)) =
                &mut binding.0
            else {
                return;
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
                Status::Uninitialized => return,
            }
        };

        if let Ok(reporter) = self.reporter.read() {
            reporter.send_task(task_progress);
        }

        self.send_progress();
    }

    pub(crate) fn set_unit(&self, progress: f64) {
        let task_progress = {
            let Ok(binding) = self.state.read() else {
                return;
            };

            match binding.0 {
                Status::Running(progress_state) => Status::Running(match progress_state.stage {
                    Stage::GettingRollbackTask(UnitProgress { current: _, index }) => {
                        Stage::GettingRollbackTask(IndexProgress { index, progress })
                    }
                    Stage::Preparing(UnitProgress { current: _, index }) => {
                        Stage::Preparing(IndexProgress { index, progress })
                    }
                    Stage::Executing(UnitProgress { current: _, index }) => {
                        Stage::Executing(IndexProgress { index, progress })
                    }
                }),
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
                Status::Uninitialized => return,
            }
        };

        if let Ok(reporter) = self.reporter.read() {
            reporter.send_task(task_progress);
        }

        self.send_progress();
    }

    fn send_progress(&self) {
        let (total_progress, stage_progress) = {
            let Ok(binding) = self.state.read() else {
                return;
            };

            let (Status::Running(progress_state) | Status::RollingBack(progress_state)) =
                &binding.0
            else {
                return;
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

        if let Ok(reporter) = self.reporter.read() {
            reporter.send_total(total_progress);
            reporter.send_stage(stage_progress);
        }
    }
}

enum ProgressReporter {
    Uninitialized,
    Ready(ProgressCallbacks),
}

impl ProgressReporter {
    fn send_total(&self, value: TotalProgress) {
        if let Self::Ready(callbacks) = self {
            (callbacks.total)(value);
        }
    }

    fn send_stage(&self, value: StageProgress) {
        if let Self::Ready(callbacks) = self {
            (callbacks.stage)(value);
        }
    }

    fn send_task(&self, value: TaskProgress) {
        if let Self::Ready(callbacks) = self {
            (callbacks.task)(value);
        }
    }
}

struct ProgressCallbacks {
    total: Box<dyn Fn(TotalProgress) + Send + Sync>,
    stage: Box<dyn Fn(StageProgress) + Send + Sync>,
    task: Box<dyn Fn(TaskProgress) + Send + Sync>,
}

pub(crate) type TotalProgress = Status<f64>;
pub(crate) type StageProgress = Status<Stage<f64>>;
pub(crate) type TaskProgress = Status<Stage<IndexProgress>>;

#[derive(Debug, Clone, Copy)]
pub struct IndexProgress {
    pub(crate) index: usize,
    pub(crate) progress: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ProgressState(Status<StageUnitProgress>);

#[derive(Debug, Clone, Copy)]
pub(crate) struct StageUnitProgress {
    pub(crate) stage: Stage<UnitProgress>,

    pub(crate) get_rollback_task: f64,
    pub(crate) prepare: f64,
    pub(crate) execute: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct UnitProgress {
    pub(crate) current: f64,
    pub(crate) index: usize,
}

#[derive(Debug, Clone, Copy, Default)]
pub enum Status<T> {
    #[default]
    Uninitialized,
    Running(T),
    RollingBack(T),
}

#[derive(Debug, Clone, Copy)]
pub enum Stage<T> {
    GettingRollbackTask(T),
    Preparing(T),
    Executing(T),
}

#[derive(Debug, Clone)]
pub(crate) struct TaskProgressWeight {
    pub(crate) get_rollback_task: f64,
    pub(crate) prepare: f64,
    pub(crate) execute: f64,
}

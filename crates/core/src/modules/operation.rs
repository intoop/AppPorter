use crate::{
    instance::{Instance, SimpleInstance},
    porter,
    prelude::*,
    task::Task,
    transaction::{
        PlannedTransaction,
        progress::{StageProgress, TaskProgress, TotalProgress},
    },
};

#[derive(Debug)]
pub struct Operation {
    pub(crate) simple_instance: SimpleInstanceType,
    pub(crate) porter: porter::Manifest,
    pub(crate) instance_id: Uuid,
    pub(crate) tasks: Vec<Task>,
}

#[derive(Debug)]
pub enum SimpleInstanceType {
    Install(SimpleInstance),
    Uninstall,
    Repair(Option<SimpleInstance>),
    Modify(Option<SimpleInstance>),
    Update(Option<SimpleInstance>),
}

impl Operation {
    #[tracing::instrument(skip(on_total_progress, on_stage_progress, on_task_progress))]
    pub fn execute(
        self,
        on_total_progress: impl Fn(TotalProgress) + Send + Sync + 'static,
        on_stage_progress: impl Fn(StageProgress) + Send + Sync + 'static,
        on_task_progress: impl Fn(TaskProgress) + Send + Sync + 'static,
    ) -> Result<()> {
        let tasks: Vec<Task> = match self.simple_instance {
            SimpleInstanceType::Install(simple_instance) => {
                let instance = Instance::from(
                    self.instance_id,
                    simple_instance,
                    self.porter.identifier,
                    self.porter.version,
                );
                self.tasks
            }
            SimpleInstanceType::Uninstall => self.tasks,
            SimpleInstanceType::Repair(simple_instance)
            | SimpleInstanceType::Modify(simple_instance)
            | SimpleInstanceType::Update(simple_instance) => self.tasks,
        };

        let transaction = PlannedTransaction::new(
            tasks,
            on_total_progress,
            on_stage_progress,
            on_task_progress,
        );
        transaction.prepare()?.execute()?;

        Ok(())
    }
}

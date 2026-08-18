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
use tokio::sync::watch;

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Operation {
    pub(crate) simple_instance: SimpleInstanceType,
    pub(crate) porter_identifier: String,
    pub(crate) porter_manifest: porter::Manifest,
    pub(crate) instance_id: Uuid,
    pub(crate) tasks: Vec<Task>,
}

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum SimpleInstanceType {
    Install(SimpleInstance),
    Uninstall,
    Repair(Option<SimpleInstance>),
    Modify(Option<SimpleInstance>),
    Update(Option<SimpleInstance>),
}

impl Operation {
    #[tracing::instrument(skip(tx_total_progress, tx_stage_progress, tx_task_progress), err)]
    pub async fn execute(
        self,
        tx_total_progress: watch::Sender<TotalProgress>,
        tx_stage_progress: watch::Sender<StageProgress>,
        tx_task_progress: watch::Sender<TaskProgress>,
    ) -> Result<()> {
        let tasks: Vec<Task> = match self.simple_instance {
            SimpleInstanceType::Install(simple_instance) => {
                let instance = Instance::from(
                    self.instance_id,
                    simple_instance,
                    self.porter_identifier,
                    self.porter_manifest.version,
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
            tx_total_progress,
            tx_stage_progress,
            tx_task_progress,
        );
        transaction.prepare().await?.execute().await?;

        Ok(())
    }
}

pub mod draft;
pub(crate) mod task;
pub(crate) mod transaction;

use tokio::sync::watch;

use crate::{
    instance::{Instance, InstanceDatabase, NewInstance},
    operation::{
        task::TaskList,
        transaction::{
            PlannedTransaction,
            progress::{StageProgress, TaskProgress, TotalProgress},
        },
    },
    plugin::porter::Porter,
    prelude::*,
};

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum Operation {
    Install(Box<InstallOperation>),
    Uninstall(Box<UninstallOperation>),
    Repair(Box<RepairOperation>),
    Modify(Box<ModifyOperation>),
    Update(Box<UpdateOperation>),
}

impl Operation {
    #[tracing::instrument(
        skip(self, tx_total_progress, tx_stage_progress, tx_task_progress),
        err
    )]
    pub async fn execute(
        self,
        tx_total_progress: watch::Sender<TotalProgress>,
        tx_stage_progress: watch::Sender<StageProgress>,
        tx_task_progress: watch::Sender<TaskProgress>,
    ) -> Result<()> {
        let tasks: Vec<TaskList> = match self {
            Operation::Install(operation) => {
                let InstallOperation {
                    porter,
                    instance,
                    tasks,
                } = *operation;

                let instance = Instance::from(
                    instance,
                    porter.manifest.identifier,
                    porter.manifest.version,
                    tasks.clone(),
                    Vec::new(), // todo
                );
                InstanceDatabase::global().await?.upsert(&instance).await?;
                tasks
            }
            Operation::Uninstall(operation) => {
                let UninstallOperation {
                    porter: _,
                    instance_id,
                    derived: _,
                    tasks,
                } = *operation;
                InstanceDatabase::global()
                    .await?
                    .remove(instance_id)
                    .await?;
                tasks
            }
            Operation::Repair(operation) => operation.tasks,
            Operation::Modify(operation) => operation.tasks,
            Operation::Update(operation) => operation.tasks,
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

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct InstallOperation {
    #[serde(skip)]
    pub(crate) porter: Porter,
    pub(crate) instance: NewInstance,
    pub(crate) tasks: Vec<TaskList>,
}

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UninstallOperation {
    #[serde(skip)]
    pub(crate) porter: Porter,
    pub(crate) instance_id: Uuid,
    #[serde(skip)]
    pub(crate) derived: bool,
    pub(crate) tasks: Vec<TaskList>,
}

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RepairOperation {
    #[serde(skip)]
    pub(crate) porter: Porter,
    pub(crate) instance_id: Uuid,
    #[serde(skip)]
    pub(crate) derived: bool,
    pub(crate) tasks: Vec<TaskList>,
}

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ModifyOperation {
    #[serde(skip)]
    pub(crate) porter: Porter,
    pub(crate) instance_id: Uuid,
    pub(crate) tasks: Vec<TaskList>,
}

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateOperation {
    #[serde(skip)]
    pub(crate) porter: Porter,
    pub(crate) instance_id: Uuid,
    pub(crate) tasks: Vec<TaskList>,
}

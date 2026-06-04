pub use inner::{
    InstallOperation, ModifyOperation, Operation, RepairOperation, UninstallOperation,
    UpdateOperation,
};

mod inner {

    use crate::{
        app::{App, AppDatabase, NewApp},
        porter::Porter,
        prelude::*,
        transaction::{
            PlannedTransaction,
            progress::{StageProgress, TaskProgress, TotalProgress},
            tasks::TaskList,
        },
    };

    #[derive(Debug, Serialize, Deserialize, Type)]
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
            tx_total_progress: OptionalSender<TotalProgress>,
            tx_stage_progress: OptionalSender<StageProgress>,
            tx_task_progress: OptionalSender<TaskProgress>,
        ) -> Result<()> {
            let tasks: Vec<TaskList> = match self {
                Operation::Install(operation) => {
                    let InstallOperation {
                        porter,
                        new_app,
                        tasks,
                    } = *operation;

                    let app = App::from(
                        new_app,
                        porter.identifier,
                        porter.metadata.version,
                        tasks.clone(),
                        Vec::new(), // todo
                    );
                    AppDatabase::global().await?.upsert_app(&app).await?;
                    tasks
                }
                Operation::Uninstall(operation) => {
                    let UninstallOperation {
                        porter: _,
                        app_id,
                        tasks,
                    } = *operation;
                    AppDatabase::global().await?.delete_app(&app_id).await?;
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

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct InstallOperation {
        #[serde(skip)]
        pub(crate) porter: Porter,
        pub(crate) new_app: NewApp,
        pub(crate) tasks: Vec<TaskList>,
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct UninstallOperation {
        #[serde(skip)]
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) tasks: Vec<TaskList>,
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct RepairOperation {
        #[serde(skip)]
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) tasks: Vec<TaskList>,
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct ModifyOperation {
        #[serde(skip)]
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) tasks: Vec<TaskList>,
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct UpdateOperation {
        #[serde(skip)]
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) tasks: Vec<TaskList>,
    }
}

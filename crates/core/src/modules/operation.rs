#![allow(clippy::redundant_closure_for_method_calls)]
pub use inner::{
    InstallOperation, ModifyOperation, Operation, RepairOperation, UninstallOperation,
    UpdateOperation,
};

mod inner {
    use crate::{
        library::{App, AppDatabase, NewApp},
        prelude::*,
        transaction::{PlannedTransaction, tasks::TaskList},
    };

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub enum Operation {
        Install(Box<InstallOperation>),
        Uninstall(Box<UninstallOperation>),
        Update(Box<UpdateOperation>),
        Modify(Box<ModifyOperation>),
        Repair(Box<RepairOperation>),
    }

    impl From<InstallOperation> for Operation {
        fn from(operation: InstallOperation) -> Self {
            Operation::Install(Box::new(operation))
        }
    }

    impl From<UninstallOperation> for Operation {
        fn from(operation: UninstallOperation) -> Self {
            Operation::Uninstall(Box::new(operation))
        }
    }

    impl From<UpdateOperation> for Operation {
        fn from(operation: UpdateOperation) -> Self {
            Operation::Update(Box::new(operation))
        }
    }

    impl From<ModifyOperation> for Operation {
        fn from(operation: ModifyOperation) -> Self {
            Operation::Modify(Box::new(operation))
        }
    }

    impl From<RepairOperation> for Operation {
        fn from(operation: RepairOperation) -> Self {
            Operation::Repair(Box::new(operation))
        }
    }

    impl Operation {
        pub async fn execute(self, tx: OptionalSender<(String, f32)>) -> Result<()> {
            let tasks: Vec<TaskList> = match self {
                Operation::Install(operation) => {
                    let InstallOperation { new_app, tasks } = *operation;
                    App::from(new_app).await?.create().await?;
                    tasks
                }
                Operation::Uninstall(operation) => {
                    if operation.deriving {
                        let db = AppDatabase::global().await?;
                        let app = db
                            .get_app_info(&operation.app_id)
                            .await?
                            .context("App not found for uninstall operation")?;
                        let mut tasks: Vec<TaskList> = app.inverse_tasks.into_iter().collect();
                        tasks.extend(operation.tasks);
                        tasks
                    } else {
                        operation.tasks
                    }
                }
                Operation::Update(_) => {
                    todo!()
                }
                Operation::Modify(_) => {
                    todo!()
                }
                Operation::Repair(operation) => {
                    if operation.deriving {
                        let db = AppDatabase::global().await?;
                        let app = db
                            .get_app_info(&operation.app_id)
                            .await?
                            .context("App not found for repair operation")?;
                        let mut tasks: Vec<TaskList> = app.forward_tasks.into_iter().collect();
                        tasks.extend(operation.tasks);
                        tasks
                    } else {
                        operation.tasks
                    }
                }
            };

            let transaction = PlannedTransaction::new(tasks, tx)?;
            transaction.prepare().await?.execute().await?;

            Ok(())
        }
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct InstallOperation {
        pub(crate) new_app: NewApp,
        pub(crate) tasks: Vec<TaskList>,
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct UninstallOperation {
        pub(crate) app_id: String,
        pub(crate) deriving: bool,
        pub(crate) tasks: Vec<TaskList>,
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct UpdateOperation {
        pub(crate) app_id: String,
        pub(crate) enabled: bool,
        pub(crate) deriving: bool,
        pub(crate) tasks: Vec<TaskList>,
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct ModifyOperation {
        pub(crate) app_id: String,
        pub(crate) enabled: bool,
        pub(crate) deriving: bool,
        pub(crate) tasks: Vec<TaskList>,
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct RepairOperation {
        pub(crate) app_id: String,
        pub(crate) enabled: bool,
        pub(crate) deriving: bool,
        pub(crate) tasks: Vec<TaskList>,
    }
}

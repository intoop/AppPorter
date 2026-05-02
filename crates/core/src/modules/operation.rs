#![allow(clippy::redundant_closure_for_method_calls)]
pub use inner::{
    InstallOperation, ModifyOperation, Operation, ReintegrateOperation, RepairOperation,
    UninstallOperation, UpdateOperation,
};

mod inner {
    use crate::{
        library::{App, AppDatabase, NewApp},
        prelude::*,
        transaction::{
            Transaction,
            tasks::{CategoryList, Forward, Task},
        },
    };

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub enum Operation {
        Install(Box<InstallOperation>),
        Uninstall(UninstallOperation),
        Update(UpdateOperation),
        Modify(ModifyOperation),
        Reintegrate(ReintegrateOperation),
        Repair(RepairOperation),
    }

    impl From<InstallOperation> for Operation {
        fn from(operation: InstallOperation) -> Self {
            Operation::Install(Box::new(operation))
        }
    }

    impl From<UninstallOperation> for Operation {
        fn from(operation: UninstallOperation) -> Self {
            Operation::Uninstall(operation)
        }
    }

    impl From<UpdateOperation> for Operation {
        fn from(operation: UpdateOperation) -> Self {
            Operation::Update(operation)
        }
    }

    impl From<ModifyOperation> for Operation {
        fn from(operation: ModifyOperation) -> Self {
            Operation::Modify(operation)
        }
    }

    impl From<ReintegrateOperation> for Operation {
        fn from(operation: ReintegrateOperation) -> Self {
            Operation::Reintegrate(operation)
        }
    }

    impl From<RepairOperation> for Operation {
        fn from(operation: RepairOperation) -> Self {
            Operation::Repair(operation)
        }
    }

    impl Operation {
        pub async fn execute(&self, tx: OptionalSender<(String, f32)>) -> Result<()> {
            let tasks: Vec<Box<dyn Task>> = match self {
                Operation::Install(operation) => operation
                    .tasks
                    .clone()
                    .into_iter()
                    .map(|task| task.into_task())
                    .collect(),
                Operation::Uninstall(operation) => {
                    if operation.deriving {
                        let db = AppDatabase::global().await?;
                        let app = db
                            .get_app_info(&operation.app_id)
                            .await?
                            .context("App not found for uninstall operation")?;
                        let mut tasks: Vec<Box<dyn Task>> = app
                            .inverse_tasks
                            .into_iter()
                            .map(|task| task.into_task())
                            .collect();
                        tasks.extend(
                            operation
                                .tasks
                                .clone()
                                .into_iter()
                                .map(|task| task.into_task()),
                        );
                        tasks
                    } else {
                        operation
                            .tasks
                            .clone()
                            .into_iter()
                            .map(|task| task.into_task())
                            .collect()
                    }
                }
                Operation::Update(operation) => {
                    todo!()
                }
                Operation::Modify(operation) => {
                    todo!()
                }
                Operation::Reintegrate(operation) => {
                    todo!()
                }
                Operation::Repair(operation) => {
                    if operation.deriving {
                        let db = AppDatabase::global().await?;
                        let app = db
                            .get_app_info(&operation.app_id)
                            .await?
                            .context("App not found for repair operation")?;
                        let mut tasks: Vec<Box<dyn Task>> = app
                            .forward_tasks
                            .into_iter()
                            .map(|task| task.into_task())
                            .collect();
                        tasks.extend(
                            operation
                                .tasks
                                .clone()
                                .into_iter()
                                .map(|task| task.into_task()),
                        );
                        tasks
                    } else {
                        operation
                            .tasks
                            .clone()
                            .into_iter()
                            .map(|task| task.into_task())
                            .collect()
                    }
                }
            };

            let mut transaction = Transaction::new(tasks, tx)?;
            transaction.execute().await?;

            match self {
                Operation::Install(operation) => {
                    App::from(operation.new_app.clone()).await?.create().await?;
                }
                Operation::Uninstall(operation) => {}
                Operation::Update(operation) => {
                    todo!()
                }
                Operation::Modify(operation) => {
                    todo!()
                }
                Operation::Reintegrate(operation) => {
                    todo!()
                }
                Operation::Repair(operation) => {
                    todo!()
                }
            }

            Ok(())
        }
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct InstallOperation {
        pub(crate) new_app: NewApp,
        pub(crate) tasks: Vec<CategoryList<Forward>>,
        pub(crate) library_path: PathBuf,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct UninstallOperation {
        pub(crate) app_id: String,
        pub(crate) deriving: bool,
        pub(crate) tasks: Vec<CategoryList<Forward>>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct UpdateOperation {
        pub(crate) app_id: String,
        pub(crate) enabled: bool,
        pub(crate) deriving: bool,
        pub(crate) tasks: Vec<CategoryList<Forward>>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct ModifyOperation {
        pub(crate) app_id: String,
        pub(crate) enabled: bool,
        pub(crate) deriving: bool,
        pub(crate) tasks: Vec<CategoryList<Forward>>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct ReintegrateOperation {
        pub(crate) app_id: String,
        pub(crate) enabled: bool,
        pub(crate) deriving: bool,
        pub(crate) tasks: Vec<CategoryList<Forward>>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct RepairOperation {
        pub(crate) app_id: String,
        pub(crate) enabled: bool,
        pub(crate) deriving: bool,
        pub(crate) tasks: Vec<CategoryList<Forward>>,
    }
}

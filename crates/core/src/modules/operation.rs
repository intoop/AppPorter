pub(crate) use inner::{
    InstallOperation, ModifyOperation, Operation, ReintegrateOperation, RepairOperation,
    UninstallOperation, UpdateOperation,
};

mod inner {
    use crate::{
        library::{App, AppDatabase, NewApp},
        prelude::*,
        transaction::{
            Transaction,
            task::{Forward, Task, TaskEnum},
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
            let tasks: Vec<TaskEnum> = match self {
                Operation::Install(operation) => operation
                    .tasks
                    .clone()
                    .into_iter()
                    .map(Into::into)
                    .collect(),
                Operation::Uninstall(operation) => {
                    if operation.deriving {
                        let db = AppDatabase::global().await?;
                        let app = db
                            .get_app_info(&operation.app_id)
                            .await?
                            .context("App not found for uninstall operation")?;
                        let mut tasks: Vec<TaskEnum> = app
                            .inverse_tasks
                            .into_iter()
                            .map(TaskEnum::Inverse)
                            .collect();
                        tasks.extend(operation.tasks.clone().into_iter().map(Into::into));
                        tasks
                    } else {
                        operation
                            .tasks
                            .clone()
                            .into_iter()
                            .map(Into::into)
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
                        let mut tasks: Vec<TaskEnum> = app
                            .forward_tasks
                            .into_iter()
                            .map(TaskEnum::Forward)
                            .collect();
                        tasks.extend(operation.tasks.clone().into_iter().map(Into::into));
                        tasks
                    } else {
                        operation
                            .tasks
                            .clone()
                            .into_iter()
                            .map(Into::into)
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
        pub new_app: NewApp,
        pub tasks: Vec<Task<Forward>>,
        pub library_path: PathBuf,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct UninstallOperation {
        pub app_id: String,
        pub deriving: bool,
        pub tasks: Vec<Task<Forward>>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct UpdateOperation {
        pub app_id: String,
        pub enabled: bool,
        pub deriving: bool,
        pub tasks: Vec<Task<Forward>>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct ModifyOperation {
        pub app_id: String,
        pub enabled: bool,
        pub deriving: bool,
        pub tasks: Vec<Task<Forward>>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct ReintegrateOperation {
        pub app_id: String,
        pub enabled: bool,
        pub deriving: bool,
        pub tasks: Vec<Task<Forward>>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct RepairOperation {
        pub app_id: String,
        pub enabled: bool,
        pub deriving: bool,
        pub tasks: Vec<Task<Forward>>,
    }
}
